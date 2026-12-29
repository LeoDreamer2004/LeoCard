use ed25519_dalek::{Signer, SigningKey};
use leocard_blackjack::{BlackjackAction, BlackjackPhase, BlackjackRuleSet};
use leocard_doudizhu::{DoudizhuMode, DoudizhuRuleSet};
use leocard_game_common::PlayerId;
use leocard_heiwu::{HeiwuAction, HeiwuError, HeiwuRuleSet, build_deck, suggest_action};
use leocard_host::{ConnectionId, Delivery, GameSetup, HostSession};
use leocard_protocol::{
    BlackjackCommand, ChatContent, ChatEmoji, ClientCommand, ClientMessage, EquippedCosmetics,
    GameKind, GameRules, GameSnapshot, GameViolation, HeiwuCommand, JoinProfile, JoinRequest,
    MahjongCommand, MahjongWinSkinId, PlayerInteractionKind, ProfileId, PublicEconomy,
    QiGui523Command, ReconnectToken, RejectReason, RequestId, RoomId, RoomModerationSnapshot,
    RoomViolation, SeatId, ServerEvent, StatsChange, UnoCommand,
};
use leocard_qigui523::QiGuiRuleSet;
use std::collections::HashMap;
use std::time::Duration;

const ROOM: RoomId = RoomId(91);
const OBSERVER: u64 = 99;

fn moderation_rules() -> [GameRules; 12] {
    [
        GameRules::QiGui523(QiGuiRuleSet {
            player_count: 4,
            ..Default::default()
        }),
        GameRules::Texas(Default::default()),
        GameRules::Shengji(Default::default()),
        GameRules::Uno(Default::default()),
        GameRules::Mahjong(Default::default()),
        GameRules::McGuess(Default::default()),
        GameRules::Blackjack(Default::default()),
        GameRules::Doudizhu(DoudizhuRuleSet {
            mode: DoudizhuMode::Four,
            ..Default::default()
        }),
        GameRules::Guandan(Default::default()),
        GameRules::MahjongLink(Default::default()),
        GameRules::DrawGuess(Default::default()),
        GameRules::Heiwu(HeiwuRuleSet::Four),
    ]
}

fn moderation(deliveries: &[Delivery]) -> &RoomModerationSnapshot {
    deliveries
        .iter()
        .find_map(|delivery| match &delivery.message.event {
            ServerEvent::RoomModerationSnapshot(room) => Some(room),
            _ => None,
        })
        .expect("authoritative room controls and roster")
}

#[test]
fn mahjong_economy_publish_updates_the_other_players_view_of_the_skin() {
    let mut room = Room::started(GameRules::Mahjong(Default::default()));
    let owner = room.snapshot(1).you();
    for skin in [MahjongWinSkinId::Sakura, MahjongWinSkinId::Default] {
        let economy = PublicEconomy {
            coins: 700,
            cosmetics: EquippedCosmetics {
                mahjong_win_skin: skin,
                ..Default::default()
            },
        };
        let deliveries = room.send(1, ClientCommand::PublishEconomy(economy));
        assert!(deliveries.iter().any(|d| d.recipient == ConnectionId(2)));
        for delivery in deliveries {
            assert!(delivery.message.stats.is_empty());
            assert_eq!(
                delivery.message.event,
                ServerEvent::EconomyChanged {
                    player: owner,
                    economy
                }
            );
        }
        let duplicate = room.send(1, ClientCommand::PublishEconomy(economy));
        assert_eq!(duplicate.len(), 1);
        assert_eq!(duplicate[0].recipient, ConnectionId(1));
        assert_eq!(
            room.snapshot(2)
                .player(owner)
                .unwrap()
                .public_profile
                .economy,
            economy
        );
    }
}

#[test]
fn host_controls_spectator_interactions_and_late_joiners_receive_the_policy_in_every_game() {
    for rules in moderation_rules() {
        let mut room = Room::started(rules);
        let forbidden = room.send(
            2,
            ClientCommand::SetSpectatorInteractionsBlocked { blocked: true },
        );
        assert!(matches!(
            forbidden[0].message.event,
            ServerEvent::Rejected {
                reason: RejectReason::Room(RoomViolation::OnlyHostCanConfigure)
            }
        ));
        let changed = room.send(
            1,
            ClientCommand::SetSpectatorInteractionsBlocked { blocked: true },
        );
        assert!(moderation(&changed).spectator_interactions_blocked);
        let joined = room.send(OBSERVER, join(99, OBSERVER));
        assert!(moderation(&joined).spectator_interactions_blocked);
        assert!(
            moderation(&joined)
                .participants
                .iter()
                .any(|player| player.spectating && player.player.name == "玩家99")
        );
        let interact = ClientCommand::Interact {
            target: PlayerId(0),
            kind: PlayerInteractionKind::Egg,
        };
        for kind in [
            PlayerInteractionKind::Egg,
            PlayerInteractionKind::EggBarrage,
        ] {
            let rejected = room.send(
                OBSERVER,
                ClientCommand::Interact {
                    target: PlayerId(0),
                    kind,
                },
            );
            assert!(matches!(
                rejected[0].message.event,
                ServerEvent::Rejected {
                    reason: RejectReason::Room(RoomViolation::SpectatorInteractionsBlocked)
                }
            ));
        }
        let chat = room.send(
            OBSERVER,
            ClientCommand::Chat {
                content: ChatContent::Text("好牌".to_owned()),
            },
        );
        assert!(
            chat.iter()
                .any(|delivery| matches!(delivery.message.event, ServerEvent::ChatMessage(_)))
        );
        let allowed = room.send(2, interact.clone());
        assert!(
            allowed.iter().any(|delivery| matches!(
                delivery.message.event,
                ServerEvent::PlayerInteraction(_)
            ))
        );
        room.send(
            1,
            ClientCommand::SetSpectatorInteractionsBlocked { blocked: false },
        );
        let allowed = room.send(OBSERVER, interact);
        assert!(
            allowed.iter().any(|delivery| matches!(
                delivery.message.event,
                ServerEvent::PlayerInteraction(_)
            ))
        );
        let disconnected = room.session.disconnect(ConnectionId(OBSERVER));
        assert!(
            moderation(&disconnected)
                .participants
                .iter()
                .any(|player| player.spectating && !player.connected)
        );
    }
}

#[test]
fn every_game_allows_the_host_to_kick_players_and_spectators_during_play() {
    for rules in moderation_rules() {
        let mut room = Room::started(rules);
        let joined = room.send(OBSERVER, join(99, OBSERVER));
        let observer = moderation(&joined)
            .participants
            .iter()
            .find(|player| player.spectating)
            .unwrap()
            .player
            .id;
        let forbidden = room.send(2, ClientCommand::KickPlayer { player: observer });
        assert!(matches!(
            forbidden[0].message.event,
            ServerEvent::Rejected {
                reason: RejectReason::Room(RoomViolation::OnlyHostCanKick)
            }
        ));
        let seated = room.snapshot(2).you();
        for (target, connection) in [(observer, OBSERVER), (seated, 2)] {
            let match_id = room.snapshot(1).match_id();
            let kicked = room.send(1, ClientCommand::KickPlayer { player: target });
            assert!(
                kicked
                    .iter()
                    .any(|delivery| delivery.recipient == ConnectionId(connection)
                        && matches!(delivery.message.event, ServerEvent::KickedFromRoom))
            );
            assert!(!room.session.is_current_connection(ConnectionId(connection)));
            assert!(
                !moderation(&kicked)
                    .participants
                    .iter()
                    .any(|player| player.player.id == target)
            );
            assert!(!kicked.iter().any(|delivery| matches!(
                delivery.message.event,
                ServerEvent::LobbySnapshot(_)
                    | ServerEvent::Rejected { .. }
                    | ServerEvent::PlayerLeft { .. }
            )));
            let rejected = room.send(connection, ClientCommand::RequestSnapshot);
            assert!(matches!(
                rejected[0].message.event,
                ServerEvent::Rejected { .. }
            ));
            assert!(!room.session.is_closed());
            assert_eq!(
                room.snapshot(1).match_id(),
                match_id,
                "kicking must not restart the match"
            );
        }
    }
}

#[test]
fn uno_and_mahjong_finish_with_kicked_seats_under_automatic_control() {
    for rules in [
        GameRules::Uno(Default::default()),
        GameRules::Mahjong(Default::default()),
    ] {
        let kind = rules.kind();
        let mut room = Room::started(rules);
        for player in 1..4 {
            room.send(
                1,
                ClientCommand::KickPlayer {
                    player: PlayerId(player),
                },
            );
        }
        if let GameSnapshot::Mahjong(game) = room.snapshot(1) {
            assert_eq!(game.players.len(), 4);
            assert!(
                game.players
                    .iter()
                    .all(|player| { player.connected == (player.player.id == PlayerId(0)) })
            );
        }
        let command = match kind {
            GameKind::Uno => UnoCommand::SetAutoPlay { enabled: true }.into(),
            _ => MahjongCommand::SetAutoPlay { enabled: true }.into(),
        };
        room.send(1, ClientCommand::Game(command));
        for _ in 0..2000 {
            room.session.advance_time(Duration::from_secs(5));
            let snapshot = room.snapshot(1);
            if let GameSnapshot::Mahjong(game) = &snapshot {
                assert_eq!(game.players.len(), 4);
            }
            if snapshot.match_complete() {
                break;
            }
        }
        assert!(
            room.snapshot(1).match_complete(),
            "{kind:?} stalled after a kick"
        );
    }
}

#[test]
fn heiwu_keeps_private_hands_and_carries_the_dealer_into_the_rematch() {
    let mut room = Room::started(HeiwuRuleSet::Four.into());
    let initial = room.snapshot(1);
    assert!(initial.escape_points().is_none());
    assert!(initial.settlement().is_none());
    let initial = initial.into_heiwu().unwrap();
    assert_eq!(initial.current_player, Some(initial.dealer));
    assert!(initial.played.is_empty());
    for connection in 2..=4 {
        let other = room.snapshot(connection).into_heiwu().unwrap();
        assert!(other.hand.iter().all(|card| !initial.hand.contains(card)));
    }
    room.send(OBSERVER, join(99, OBSERVER));
    let rejected = room.send(
        OBSERVER,
        ClientCommand::Game(HeiwuCommand::Act(HeiwuAction::Pass).into()),
    );
    assert!(matches!(
        rejected[0].message.event,
        ServerEvent::Rejected { .. }
    ));
    let rejected = room.send(
        1,
        ClientCommand::Game(HeiwuCommand::Act(HeiwuAction::Pass).into()),
    );
    assert!(matches!(
        rejected[0].message.event,
        ServerEvent::Rejected {
            reason: RejectReason::Game(GameViolation::Heiwu(HeiwuError::CannotPass))
        }
    ));
    room.send(
        1,
        ClientCommand::Game(HeiwuCommand::Act(HeiwuAction::Play(vec![initial.hand[0]])).into()),
    );
    let next_seat = room.snapshot(4).into_heiwu().unwrap();
    assert_eq!(next_seat.current_player, Some(next_seat.you));
    assert_eq!(next_seat.played, [initial.hand[0]]);
    room.send(
        4,
        ClientCommand::Game(HeiwuCommand::SetAutoPlay { enabled: true }.into()),
    );
    room.session.advance_time(Duration::from_secs(1));
    let automatic = room.snapshot(1).into_heiwu().unwrap();
    assert!(
        automatic
            .players
            .iter()
            .any(|view| view.player.id == next_seat.you && view.trick_action.is_some())
    );
    room.send(
        4,
        ClientCommand::Game(HeiwuCommand::SetAutoPlay { enabled: false }.into()),
    );
    for _ in 0..256 {
        let game = room.snapshot(1).into_heiwu().unwrap();
        let Some(current) = game.current_player else {
            break;
        };
        let connection = u64::from(current.0) + 1;
        let own = room.snapshot(connection).into_heiwu().unwrap();
        let action = suggest_action(
            &own.hand,
            own.leading.as_ref().map(|(_, cards)| cards.as_slice()),
        );
        let deliveries = room.send(
            connection,
            ClientCommand::Game(HeiwuCommand::Act(action).into()),
        );
        assert!(
            deliveries
                .iter()
                .all(|delivery| !matches!(delivery.message.event, ServerEvent::Rejected { .. }))
        );
    }
    let complete = room.snapshot(1);
    assert_eq!(
        complete.settlement(),
        Some((initial.match_id, [].as_slice()))
    );
    let complete = complete.into_heiwu().unwrap();
    let result = complete.result.unwrap();
    assert_eq!(result.finish_order.len(), 4);
    assert!(complete.players.iter().all(|view| view.remaining == 0));
    let mut public_cards = complete.played;
    public_cards.sort_unstable();
    assert_eq!(public_cards, build_deck());
    for connection in 1..=4 {
        room.send(connection, ClientCommand::PlayAgain);
    }
    let next = room.snapshot(1).into_heiwu().unwrap();
    assert_ne!(next.match_id, initial.match_id);
    assert!(next.played.is_empty());
    assert_eq!(next.dealer, result.next_dealer);
    assert_eq!(next.current_player, Some(result.next_dealer));
}

#[test]
fn heiwu_host_can_switch_to_three_in_the_lobby_but_not_during_play() {
    let mut room = Room {
        session: HostSession::new(ROOM, GameSetup::shuffled(52300, HeiwuRuleSet::Four.into()))
            .unwrap(),
        requests: HashMap::new(),
    };
    for connection in 1..=3 {
        room.send(connection, join(connection as u8, connection));
    }
    let set_rules = |rules| ClientCommand::Game(HeiwuCommand::UpdateRules(rules).into());
    let rejected = room.send(2, set_rules(HeiwuRuleSet::Three));
    assert!(matches!(
        rejected[0].message.event,
        ServerEvent::Rejected {
            reason: RejectReason::Room(RoomViolation::OnlyHostCanConfigure)
        }
    ));
    let updated = room.send(1, set_rules(HeiwuRuleSet::Three));
    assert!(
        updated
            .iter()
            .any(|delivery| matches!(&delivery.message.event,
        ServerEvent::LobbySnapshot(lobby) if lobby.rules.heiwu() == Some(&HeiwuRuleSet::Three)))
    );
    for connection in 1..=3 {
        room.send(connection, ClientCommand::SetReady { ready: true });
    }
    room.send(1, ClientCommand::StartGame);
    let game = room.snapshot(1).into_heiwu().unwrap();
    assert_eq!(game.rules, HeiwuRuleSet::Three);
    assert_eq!(game.players.len(), 3);
    assert_eq!(game.hand.len(), 18);
    assert!(
        game.players
            .iter()
            .all(|view| view.seat.0 < 3 && view.remaining == 18)
    );
    let rejected = room.send(1, set_rules(HeiwuRuleSet::Four));
    assert!(matches!(
        rejected[0].message.event,
        ServerEvent::Rejected {
            reason: RejectReason::Game(GameViolation::GameAlreadyStarted)
        }
    ));
}

struct Room {
    session: HostSession,
    requests: HashMap<u64, u64>,
}

impl Room {
    fn started(rules: GameRules) -> Self {
        let mut room = Self {
            session: HostSession::new(ROOM, GameSetup::shuffled(52300, rules)).unwrap(),
            requests: HashMap::new(),
        };
        for connection in 1..=4 {
            room.send(connection, join(connection as u8, connection));
            room.send(
                connection,
                ClientCommand::SelectSeat {
                    seat: SeatId(connection as u8 - 1),
                },
            );
            room.send(connection, ClientCommand::SetReady { ready: true });
        }
        let deliveries = room.send(1, ClientCommand::StartGame);
        assert!(
            deliveries
                .iter()
                .any(|delivery| matches!(delivery.message.event, ServerEvent::GameStarted { .. })),
            "{deliveries:?}"
        );
        room
    }

    fn send(&mut self, connection: u64, command: ClientCommand) -> Vec<Delivery> {
        let request = self.requests.entry(connection).or_default();
        *request += 1;
        self.session.handle(
            ConnectionId(connection),
            ClientMessage::new(ROOM, RequestId(*request), command),
        )
    }

    fn finish_blackjack_hand(&mut self) {
        for _ in 0..100 {
            let snapshot = self.snapshot(1).into_blackjack().unwrap();
            if snapshot.phase == BlackjackPhase::Complete {
                break;
            }
            for connection in 1..=4 {
                let snapshot = self.snapshot(connection).into_blackjack().unwrap();
                if snapshot.current_player != Some(PlayerId(connection as u8 - 1)) {
                    continue;
                }
                let action = if snapshot.phase == BlackjackPhase::Betting {
                    BlackjackAction::Bet { amount: 2 }
                } else {
                    BlackjackAction::Stand
                };
                self.send(
                    connection,
                    ClientCommand::Game(BlackjackCommand::Act { action }.into()),
                );
            }
            self.session.advance_time(Duration::from_secs(5));
        }
    }

    fn snapshot(&mut self, connection: u64) -> GameSnapshot {
        game_snapshot(
            self.send(connection, ClientCommand::RequestSnapshot),
            connection,
        )
    }
}

fn join(identity: u8, token: u64) -> ClientCommand {
    let key = SigningKey::from_bytes(&[identity; 32]);
    let mut request = JoinRequest {
        name: format!("玩家{identity}"),
        reconnect_token: ReconnectToken(token),
        profile_id: ProfileId(key.verifying_key().to_bytes()),
        reference_points: 0,
        completed_games: 0,
        profile: JoinProfile::default(),
        identity_signature: Vec::new(),
        avatar_png: None,
    };
    request.identity_signature = key
        .sign(&request.identity_payload(ROOM))
        .to_bytes()
        .to_vec();
    ClientCommand::join(request)
}

fn game_snapshot(deliveries: Vec<Delivery>, connection: u64) -> GameSnapshot {
    deliveries
        .into_iter()
        .find_map(|delivery| match delivery.message.event {
            ServerEvent::GameSnapshot(snapshot)
                if delivery.recipient == ConnectionId(connection) =>
            {
                Some(snapshot)
            }
            _ => None,
        })
        .expect("recipient receives a game snapshot")
}

fn assert_spectator_view(mut view: GameSnapshot, target: GameSnapshot) {
    if let GameSnapshot::Mahjong(game) = &mut view {
        for player in &mut game.players {
            let hand = player
                .spectator_hand
                .take()
                .expect("spectator sees every hand");
            assert_eq!(hand.tiles.len(), usize::from(player.concealed_count));
            if player.player.id == game.you {
                assert_eq!(hand.tiles, game.your_hand);
                assert_eq!(hand.drawn_tile, game.your_drawn_tile);
            }
        }
    }
    // Removing spectator-only data must yield exactly the selected player's private view.
    assert_eq!(view, target);
}

#[test]
fn midgame_spectators_share_selected_player_views_but_cannot_play_in_all_games() {
    for rules in [
        GameRules::QiGui523(QiGuiRuleSet {
            player_count: 4,
            ..Default::default()
        }),
        GameRules::Guandan(Default::default()),
        GameRules::Texas(Default::default()),
        GameRules::Shengji(Default::default()),
        GameRules::Uno(Default::default()),
        GameRules::Mahjong(Default::default()),
        GameRules::McGuess(Default::default()),
        GameRules::Blackjack(Default::default()),
        GameRules::Doudizhu(DoudizhuRuleSet {
            mode: DoudizhuMode::Four,
            ..Default::default()
        }),
    ] {
        let mut room = Room::started(rules);
        room.session.advance_time(Duration::from_secs(2));
        let joined = room.send(OBSERVER, join(99, OBSERVER));
        assert!(
            joined
                .iter()
                .any(|delivery| delivery.recipient == ConnectionId(1)
                    && matches!(&delivery.message.event, ServerEvent::SpectatorJoined { name }
                if name == "玩家99"))
        );
        let spectator = joined
            .iter()
            .find_map(|delivery| match delivery.message.event {
                ServerEvent::Joined { you } if delivery.recipient == ConnectionId(OBSERVER) => {
                    Some(you)
                }
                _ => None,
            })
            .unwrap();
        let snapshot = game_snapshot(joined, OBSERVER);
        assert_ne!(spectator, snapshot.you());
        assert!(!snapshot.match_complete());
        let mahjong = matches!(snapshot, GameSnapshot::Mahjong(_));
        assert_spectator_view(snapshot, room.snapshot(1));
        if mahjong {
            // Deal a pack to each seat so the comparison also covers non-empty private hands.
            for _ in 0..4 {
                let dealt = room.session.advance_time(Duration::from_secs(1));
                assert_spectator_view(game_snapshot(dealt, OBSERVER), room.snapshot(1));
            }
        }
        for connection in 1..=4 {
            let target = room.snapshot(connection);
            let switched = room.send(
                OBSERVER,
                ClientCommand::SpectatePlayer {
                    player: target.you(),
                },
            );
            assert_spectator_view(game_snapshot(switched, OBSERVER), target);
        }
        let invalid = room.send(
            OBSERVER,
            ClientCommand::SpectatePlayer { player: spectator },
        );
        assert!(
            invalid
                .iter()
                .any(|delivery| matches!(delivery.message.event, ServerEvent::Rejected { .. }))
        );
        let forbidden = room.send(
            1,
            ClientCommand::SpectatePlayer {
                player: PlayerId(1),
            },
        );
        assert!(
            forbidden
                .iter()
                .any(|delivery| matches!(delivery.message.event, ServerEvent::Rejected { .. }))
        );
        let interactions = room.send(
            OBSERVER,
            ClientCommand::Interact {
                target: PlayerId(0),
                kind: PlayerInteractionKind::Flower,
            },
        );
        assert!(interactions.iter().any(|delivery| matches!(&delivery.message.event,
            ServerEvent::PlayerInteraction(event) if event.source == spectator && event.target == PlayerId(0))));
        let other = room
            .send(OBSERVER + 1, join(100, OBSERVER + 1))
            .into_iter()
            .find_map(|delivery| match delivery.message.event {
                ServerEvent::Joined { you } if delivery.recipient == ConnectionId(OBSERVER + 1) => {
                    Some(you)
                }
                _ => None,
            })
            .unwrap();
        for (connection, source) in [(1, PlayerId(0)), (OBSERVER + 1, other)] {
            let interactions = room.send(
                connection,
                ClientCommand::Interact {
                    target: spectator,
                    kind: PlayerInteractionKind::EggBarrage,
                },
            );
            assert!(interactions.iter().any(|delivery| matches!(&delivery.message.event,
                ServerEvent::PlayerInteraction(event) if event.source == source && event.target == spectator)));
        }
        let stats = room
            .send(1, ClientCommand::RequestSnapshot)
            .into_iter()
            .flat_map(|d| d.message.stats)
            .find_map(|update| match update.change {
                StatsChange::Full(stats) if update.player == spectator => stats.interactions,
                _ => None,
            })
            .unwrap();
        assert_eq!(stats.eggs_received, 200);
        assert_spectator_view(room.snapshot(OBSERVER), room.snapshot(4));
        for command in [
            ClientCommand::Game(QiGui523Command::Pass.into()),
            ClientCommand::PlayAgain,
            ClientCommand::SetReady { ready: true },
        ] {
            let rejected = room.send(OBSERVER, command);
            assert!(matches!(
                &rejected[0].message.event,
                ServerEvent::Rejected {
                    reason: RejectReason::Room(RoomViolation::SpectatorCannotAct)
                }
            ));
        }
        room.snapshot(1);
        assert!(room.session.is_current_connection(ConnectionId(OBSERVER)));
        assert!(
            room.send(OBSERVER, ClientCommand::LeaveRoom)
                .iter()
                .any(|delivery| matches!(delivery.message.event, ServerEvent::LeftRoom))
        );
        assert!(!room.session.is_current_connection(ConnectionId(OBSERVER)));
    }
}

#[test]
fn spectators_can_broadcast_attributed_text_emoji_and_quick_voice() {
    let mut room = Room::started(GameRules::QiGui523(QiGuiRuleSet {
        player_count: 4,
        ..Default::default()
    }));
    let spectator = room
        .send(OBSERVER, join(99, OBSERVER))
        .into_iter()
        .find_map(|delivery| match delivery.message.event {
            ServerEvent::Joined { you } if delivery.recipient == ConnectionId(OBSERVER) => {
                Some(you)
            }
            _ => None,
        })
        .unwrap();
    let deliveries = room.send(
        OBSERVER,
        ClientCommand::Chat {
            content: ChatContent::Text("  好牌  ".to_owned()),
        },
    );
    assert_eq!(deliveries.len(), 5);
    for connection in [1, 2, 3, 4, OBSERVER] {
        let delivery = deliveries
            .iter()
            .find(|delivery| delivery.recipient == ConnectionId(connection))
            .unwrap();
        let ServerEvent::ChatMessage(message) = &delivery.message.event else {
            panic!("expected a broadcast chat message");
        };
        assert_eq!(message.source, spectator);
        assert_eq!(message.spectator_name.as_deref(), Some("玩家99"));
        assert_eq!(message.content, ChatContent::Text("好牌".to_owned()));
    }
    for content in [
        ChatContent::Emoji(ChatEmoji::Laugh),
        ChatContent::QuickVoice(0),
    ] {
        let deliveries = room.send(
            OBSERVER,
            ClientCommand::Chat {
                content: content.clone(),
            },
        );
        assert_eq!(deliveries.len(), 5);
        for delivery in deliveries {
            assert!(
                matches!(&delivery.message.event, ServerEvent::ChatMessage(message)
                if message.source == spectator
                    && message.spectator_name.as_deref() == Some("玩家99")
                    && message.content == content)
            );
        }
    }
}

#[test]
fn verified_reconnect_restores_the_original_player_instead_of_becoming_an_observer() {
    let mut room = Room::started(GameRules::QiGui523(QiGuiRuleSet {
        player_count: 4,
        ..Default::default()
    }));
    let before = room.snapshot(2);
    room.session.disconnect(ConnectionId(2));
    let replies = room.send(52, join(2, 502));
    let joined = replies
        .iter()
        .find(|d| {
            d.recipient == ConnectionId(52) && matches!(d.message.event, ServerEvent::Joined { .. })
        })
        .unwrap();
    assert_eq!(joined.message.stats.len(), 4);
    assert!(
        joined
            .message
            .stats
            .iter()
            .all(|u| matches!(u.change, StatsChange::Full(_)))
    );
    let resumed = game_snapshot(replies, 52);
    assert_eq!(resumed.you(), before.you());
    assert_eq!(resumed.match_id(), before.match_id());
    assert!(!resumed.qigui523().unwrap().your_hand.is_empty());
    assert!(!room.session.is_current_connection(ConnectionId(2)));
    assert!(room.session.is_current_connection(ConnectionId(52)));
    let observer = game_snapshot(room.send(OBSERVER, join(99, OBSERVER)), OBSERVER);
    room.session.disconnect(ConnectionId(OBSERVER));
    let observer_resumed = game_snapshot(room.send(199, join(99, 199)), 199);
    assert_eq!(observer.you(), observer_resumed.you());
    assert_eq!(observer_resumed, room.snapshot(1));
    let rejected = room.send(53, join(2, 503));
    assert!(matches!(
        rejected[0].message.event,
        ServerEvent::Rejected { .. }
    ));
}

#[test]
fn observers_enter_the_lobby_and_get_seats_before_the_next_match() {
    let mut room = Room::started(GameRules::Blackjack(BlackjackRuleSet {
        rounds: 1,
        ..Default::default()
    }));
    room.send(OBSERVER, join(99, OBSERVER));
    room.finish_blackjack_hand();
    assert!(room.snapshot(1).match_complete());
    let deliveries = room.send(1, ClientCommand::PlayAgain);
    let observer_id = deliveries
        .iter()
        .find_map(|delivery| match delivery.message.event {
            ServerEvent::Joined { you } if delivery.recipient == ConnectionId(OBSERVER) => {
                Some(you)
            }
            _ => None,
        })
        .expect("observer receives their new seated identity");
    assert!(observer_id.0 < 128);
    assert!(
        deliveries
            .iter()
            .filter(|d| d.recipient == ConnectionId(OBSERVER))
            .flat_map(|d| &d.message.stats)
            .any(|update| update.player == observer_id
                && matches!(update.change, StatsChange::Full(_)))
    );
    let lobby = deliveries
        .iter()
        .find_map(|delivery| match &delivery.message.event {
            ServerEvent::LobbySnapshot(lobby) if delivery.recipient == ConnectionId(OBSERVER) => {
                Some(lobby)
            }
            _ => None,
        })
        .unwrap();
    assert_eq!(lobby.players.len(), 5);
    let observer = lobby
        .players
        .iter()
        .find(|player| player.player.id == observer_id)
        .unwrap();
    assert!(observer.seat.is_some() && !observer.ready);
    assert_eq!(observer.player.completed_games, 0);
    room.send(OBSERVER, ClientCommand::SetReady { ready: true });
    for connection in 1..=4 {
        room.send(connection, ClientCommand::SetReady { ready: true });
    }
    let restarted = room.send(1, ClientCommand::StartGame);
    assert_eq!(
        game_snapshot(restarted, OBSERVER)
            .blackjack()
            .unwrap()
            .players
            .len(),
        5
    );
}

#[test]
fn an_observer_does_not_interrupt_a_match_between_hands() {
    let mut room = Room::started(GameRules::Blackjack(BlackjackRuleSet {
        rounds: 2,
        ..Default::default()
    }));
    room.send(OBSERVER, join(99, OBSERVER));
    room.finish_blackjack_hand();
    assert!(!room.snapshot(1).match_complete());
    for connection in 1..=4 {
        let deliveries = room.send(connection, ClientCommand::PlayAgain);
        assert!(
            !deliveries
                .iter()
                .any(|delivery| matches!(delivery.message.event, ServerEvent::LobbySnapshot(_)))
        );
    }
    let next = room.snapshot(OBSERVER).into_blackjack().unwrap();
    assert_eq!(next.round, 2);
    assert_eq!(next.you, room.snapshot(1).you());
    assert_eq!(next.players.len(), 4);
}

#[test]
fn negotiated_exit_needs_a_strict_majority_and_only_removes_the_requester() {
    for rules in moderation_rules() {
        let mut room = Room::started(rules);
        room.send(OBSERVER, join(99, OBSERVER));
        let start = room.send(2, ClientCommand::RequestLeaveVote);
        let poll = moderation(&start).leave_vote.as_ref().unwrap();
        assert_eq!(
            (poll.approvals(), poll.required(), poll.votes.len()),
            (1, 3, 4)
        );
        let yes = ClientCommand::VoteLeave {
            vote: poll.id,
            agree: true,
        };
        for connection in [OBSERVER, 2] {
            assert!(matches!(
                room.send(connection, yes.clone())[0].message.event,
                ServerEvent::Rejected { .. }
            ));
        }
        let half = room.send(1, yes.clone());
        assert_eq!(
            moderation(&half).leave_vote.as_ref().unwrap().approvals(),
            2
        );
        assert!(room.session.is_current_connection(ConnectionId(2)));
        assert!(matches!(
            room.send(1, yes.clone())[0].message.event,
            ServerEvent::Rejected { .. }
        ));
        let passed = room.send(3, yes);
        assert!(
            passed.iter().any(|d| d.recipient == ConnectionId(2)
                && matches!(d.message.event, ServerEvent::LeftRoom))
        );
        assert!(!room.session.is_current_connection(ConnectionId(2)));
        assert!(room.session.is_current_connection(ConnectionId(3)));
        assert!(moderation(&passed).leave_vote.is_none());
        assert!(
            moderation(&passed)
                .participants
                .iter()
                .all(|p| p.player.reference_points == 0)
        );
        assert!(!room.session.is_closed());
    }
}

#[test]
fn failed_expired_and_stale_votes_never_remove_a_player() {
    let mut room = Room::started(GameRules::Uno(Default::default()));
    let start = room.send(2, ClientCommand::RequestLeaveVote);
    let id = moderation(&start).leave_vote.as_ref().unwrap().id;
    let no = ClientCommand::VoteLeave {
        vote: id,
        agree: false,
    };
    room.send(1, no.clone());
    let rejected = room.send(3, no.clone());
    assert!(moderation(&rejected).leave_vote.is_none());
    let retry = room.send(2, ClientCommand::RequestLeaveVote);
    let second = moderation(&retry).leave_vote.as_ref().unwrap();
    assert_ne!(second.id, id);
    assert!(matches!(
        room.send(4, no)[0].message.event,
        ServerEvent::Rejected { .. }
    ));
    room.session
        .advance_time(Duration::from_secs(u64::from(second.seconds_left)));
    let expired = room.send(2, ClientCommand::RequestSnapshot);
    assert!(moderation(&expired).leave_vote.is_none());
    assert!(room.session.is_current_connection(ConnectionId(2)));
    room.send(2, ClientCommand::RequestLeaveVote);
    let closed = room.send(1, ClientCommand::LeaveRoom);
    assert!(room.session.is_closed());
    assert!(
        closed
            .iter()
            .all(|d| matches!(d.message.event, ServerEvent::RoomClosed))
    );
}

#[test]
fn forced_exit_charges_last_place_once_and_only_shares_the_extra() {
    let mut room = Room::started(GameRules::Uno(Default::default()));
    room.session.disconnect(ConnectionId(3));
    let left = room.send(2, ClientCommand::LeaveRoom);
    let mut messages = left.iter().filter(|d| d.recipient == ConnectionId(2));
    let ServerEvent::EscapeSettlement(receipt) = &messages.next().unwrap().message.event else {
        panic!("missing escape settlement")
    };
    assert!(matches!(
        messages.next().unwrap().message.event,
        ServerEvent::LeftRoom
    ));
    assert_eq!(receipt.changes.len(), 4);
    for change in &receipt.changes {
        assert_eq!(
            change.delta,
            if change.player == receipt.escaped {
                -5
            } else {
                1
            }
        );
    }
    let reconnect = room.send(5, join(3, 3));
    assert!(reconnect.iter().any(|d| d.recipient == ConnectionId(5)
        && matches!(&d.message.event, ServerEvent::EscapeSettlement(saved) if saved == receipt)));
    let second = room.send(4, ClientCommand::LeaveRoom);
    assert!(second.iter().any(|d| matches!(&d.message.event, ServerEvent::EscapeSettlement(next)
        if next.changes.len() == 3 && next.changes.iter().any(|c| c.player == next.escaped && c.delta == -4))));
    assert!(
        room.send(4, ClientCommand::LeaveRoom)
            .iter()
            .all(|d| !matches!(d.message.event, ServerEvent::EscapeSettlement(_)))
    );
}
