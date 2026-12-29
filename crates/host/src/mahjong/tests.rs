use super::automation::MahjongBotInput;
use super::{MAHJONG_DEAL_INTERVAL, MAHJONG_DICE_INTERVAL, MahjongSession};
use crate::ConnectionId;
use crate::features::GameSnapshotView;
use ed25519_dalek::{Signer, SigningKey};
use leocard_game_common::PlayerId;
use leocard_mahjong::{
    MahjongBotAction, MahjongBotObservation, MahjongFan, MahjongFanValue, MahjongGameState,
    MahjongMatchLength, MahjongMatchProgress, MahjongPhase, MahjongRuleSet, MahjongScoreResult,
    MahjongSuit, MahjongTile, MahjongTileKind, MahjongWallBreak, MahjongWinRecord, build_deck,
};
use leocard_protocol::{
    ClientCommand, ClientMessage, GameCommand, GameEvent, GameSnapshot, JoinProfile, JoinRequest,
    MahjongCommand, MahjongEvent, MahjongHandResultView, MahjongPhaseView, MahjongSnapshot,
    MatchId, ProfileId, ReconnectToken, RequestId, RoomId, SeatId, ServerEvent, ServerMessage,
    decode_frame, encode_frame, join_identity_payload,
};
use std::collections::HashSet;
use std::thread;
use std::time::{Duration, Instant};

const ROOM: RoomId = RoomId(2014);

#[test]
fn match_profile_counts_major_fan_draw_and_false_win_once() {
    let mut session =
        MahjongSession::new(ROOM, 52300, MahjongRuleSet::default(), build_deck()).unwrap();
    for index in 0..4 {
        session.handle(
            ConnectionId(index + 1),
            message(1, join_command(&format!("玩家{index}"), index + 1)),
        );
    }
    let mut game = MahjongGameState::new_with_deck(
        MahjongRuleSet::default(),
        dealer_winning_deck(),
        PlayerId(0),
    )
    .unwrap();
    while matches!(game.phase(), MahjongPhase::Dealing { .. }) {
        game.advance_deal().unwrap();
    }
    game.discard(PlayerId(0), game.last_drawn().unwrap())
        .unwrap();
    session.game = Some(game);
    let tile = build_deck()[0];
    let events = [
        MahjongEvent::FalseWin {
            player: PlayerId(2),
            deltas: [10, 10, -30, 10],
        },
        MahjongEvent::HandFinished {
            result: MahjongHandResultView {
                match_length: MahjongMatchLength::SingleHand,
                match_progress: MahjongMatchProgress {
                    completed_hands: 1,
                    exhaustive_draws: 0,
                },
                winners: vec![MahjongWinRecord {
                    player: PlayerId(0),
                    from: Some(PlayerId(1)),
                    concealed_hand: true,
                    winning_tile: tile,
                    wait_kind_count: 1,
                    score: MahjongScoreResult {
                        fans: vec![MahjongFanValue {
                            fan: MahjongFan::BigFourWinds,
                            count: 1,
                            points: 88,
                        }],
                        points_without_flowers: 88,
                        flower_points: 0,
                        total_points: 88,
                    },
                }],
                exhaustive_draw: false,
                deltas: [104, -88, -8, -8],
                match_scores: [104, -88, -8, -8],
                match_complete: true,
                sequence_index: 0,
                reference_changes: Vec::new(),
            },
        },
    ];
    // 四人中一名机器人仍可记录，非开发者模式下两名机器人时禁止记录。
    session.room.players[3].is_bot = true;
    assert!(session.room.records_game_progress());
    let broadcasts = session
        .room
        .broadcast_game_events(events.clone(), Some((MatchId([1; 16]), Some(0))));
    assert!(!broadcasts.is_empty());
    assert!(broadcasts.iter().all(|delivery| {
        delivery
            .message
            .game_context
            .is_some_and(|context| context.records_progress)
    }));
    {
        let mut with_bot = session.clone();
        // 两名真人、一名机器人恰好达到三分之一，开发者模式仍应记录。
        with_bot.room.players[2].left = true;
        assert_eq!(
            with_bot.room.records_game_progress(),
            cfg!(feature = "developer")
        );
        with_bot.room.players[2].left = false;
        with_bot.room.players[2].is_bot = true;
        with_bot.room.players[3].connected = false;
        let broadcasts = with_bot
            .room
            .broadcast_game_events(events.clone(), Some((MatchId([1; 16]), Some(0))));
        assert!(!broadcasts.is_empty());
        assert!(broadcasts.iter().all(|delivery| {
            delivery
                .message
                .game_context
                .is_some_and(|context| context.records_progress == cfg!(feature = "developer"))
        }));
        with_bot.record_statistics(&events[..1]);
        assert!(with_bot.finished_reference_changes.is_none());
        with_bot.record_statistics(&events[1..]);
        let changes = with_bot.finished_reference_changes.as_ref().unwrap();
        if cfg!(feature = "developer") {
            assert_eq!(changes.len(), 4);
            assert!(with_bot.room.players.iter().all(|player| {
                player.stats.games.mahjong.is_some() && player.completed_games == 1
            }));
        } else {
            assert!(changes.is_empty());
            assert!(with_bot.room.players.iter().all(|player| {
                player.stats == Default::default()
                    && player.reference_points == 0
                    && player.completed_games == 0
            }));
        }
    }

    session.record_statistics(&events);
    let winner = session.room.players[0]
        .stats
        .games
        .mahjong
        .as_ref()
        .unwrap();
    assert_eq!((winner.total_win_turns, winner.wins_with_turns), (2, 1));
    assert_eq!(
        (
            winner.wins,
            winner.total_win_fan,
            winner.major_fan_counts[0]
        ),
        (1, 88, 1)
    );
    assert_eq!(
        session.room.players[1]
            .stats
            .games
            .mahjong
            .as_ref()
            .unwrap()
            .discards_into_win,
        1
    );
    assert_eq!(
        session.room.players[2]
            .stats
            .games
            .mahjong
            .as_ref()
            .unwrap()
            .false_wins,
        1
    );
    assert_eq!(
        session.finished_reference_changes.as_ref().unwrap().len(),
        4
    );
    assert_eq!(
        session.room.players[0]
            .public_profile
            .achievements
            .by_tier(),
        [0, 0, 0]
    );
    session.record_statistics(&events[1..]);
    assert_eq!(
        session.room.players[0]
            .public_profile
            .achievements
            .by_tier(),
        [0, 0, 0]
    );
}

fn message(request: u64, command: ClientCommand) -> ClientMessage {
    ClientMessage::new(ROOM, RequestId(request), command)
}

fn join_command(name: &str, token: u64) -> ClientCommand {
    let mut secret = [0; 32];
    secret[..8].copy_from_slice(&token.to_be_bytes());
    secret[8] = 14;
    let key = SigningKey::from_bytes(&secret);
    let reconnect_token = ReconnectToken(token);
    let profile = JoinProfile::default();
    let payload = join_identity_payload(ROOM, reconnect_token, name, 0, 0, &profile);
    ClientCommand::join(JoinRequest {
        name: name.to_owned(),
        reconnect_token,
        profile_id: ProfileId(key.verifying_key().to_bytes()),
        reference_points: 0,
        completed_games: 0,
        profile,
        identity_signature: key.sign(&payload).to_bytes().to_vec(),
        avatar_png: None,
    })
}

fn dealer_winning_deck() -> Vec<MahjongTile> {
    let kinds = [
        (1, 0),
        (1, 1),
        (1, 2),
        (2, 0),
        (2, 1),
        (2, 2),
        (3, 0),
        (3, 1),
        (3, 2),
        (4, 0),
        (4, 1),
        (4, 2),
        (5, 0),
        (5, 1),
    ];
    let selected = kinds
        .into_iter()
        .map(|(rank, copy)| {
            MahjongTile::new(MahjongTileKind::suited(MahjongSuit::Characters, rank), copy)
        })
        .collect::<Vec<_>>();
    let selected_set = selected.iter().copied().collect::<HashSet<_>>();
    let mut remaining = build_deck()
        .into_iter()
        .filter(|tile| !selected_set.contains(tile))
        .collect::<Vec<_>>();
    let mut deck = Vec::with_capacity(144);
    for round in 0..3 {
        deck.extend_from_slice(&selected[round * 4..round * 4 + 4]);
        for _ in 0..3 {
            deck.extend(remaining.drain(..4));
        }
    }
    deck.push(selected[12]);
    deck.extend(remaining.drain(..3));
    deck.push(selected[13]);
    deck.extend(remaining);
    deck
}

fn finish_server_deal(session: &mut MahjongSession) {
    if matches!(
        session.game_view(PlayerId(0)).phase,
        MahjongPhaseView::RollingDice
    ) {
        assert!(!session.advance_time(MAHJONG_DICE_INTERVAL).is_empty());
    }
    while matches!(
        session.game().expect("game remains active").phase(),
        MahjongPhase::Dealing { .. }
    ) {
        assert!(!session.advance_time(MAHJONG_DEAL_INTERVAL).is_empty());
    }
    assert!(matches!(
        session.game().expect("game remains active").phase(),
        MahjongPhase::Playing
    ));
}

fn session_with_deal_order(mut deck: Vec<MahjongTile>) -> MahjongSession {
    let dice = MahjongWallBreak::new([1, 2]).unwrap();
    deck.rotate_right(dice.first_tile_index(PlayerId(0)));
    let mut session = MahjongSession::new(ROOM, 52300, MahjongRuleSet::default(), deck).unwrap();
    session.opening_dice = dice;
    session
}

#[test]
fn four_clients_receive_private_views_and_continue_at_the_table() {
    let mut session = session_with_deal_order(dealer_winning_deck());
    let connections = [
        ConnectionId(10),
        ConnectionId(20),
        ConnectionId(30),
        ConnectionId(40),
    ];
    for (index, connection) in connections.into_iter().enumerate() {
        session.handle(
            connection,
            message(1, join_command(&format!("玩家{index}"), index as u64 + 1)),
        );
    }
    for (index, player) in session.room.players.iter_mut().enumerate() {
        player.seat = Some(SeatId(index as u8));
    }
    for connection in connections.into_iter().skip(1) {
        session.handle(
            connection,
            message(2, ClientCommand::SetReady { ready: true }),
        );
    }
    let deliveries = session.handle(connections[0], message(2, ClientCommand::StartGame));
    let snapshots = deliveries
        .iter()
        .filter_map(|delivery| match &delivery.message.event {
            ServerEvent::GameSnapshot(GameSnapshot::Mahjong(snapshot)) => {
                Some((delivery.recipient, snapshot))
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(snapshots.len(), 4);
    for (_, snapshot) in &snapshots {
        assert_eq!(snapshot.players.len(), 4);
        assert!(matches!(snapshot.phase, MahjongPhaseView::RollingDice));
        assert_eq!(snapshot.wall_break.dice(), [1, 2]);
        assert_eq!(snapshot.wall_len, 144);
        assert!(snapshot.your_hand.is_empty());
        assert_eq!(
            snapshot.your_hand.len(),
            usize::from(snapshot.players[snapshot.you.0 as usize].concealed_count)
        );
        assert!(
            snapshot.players.iter().all(|player| {
                player.player.id == snapshot.you || player.revealed_hand.is_none()
            })
        );
    }

    let dealer_connection = snapshots
        .iter()
        .find_map(|(connection, snapshot)| (snapshot.you == PlayerId(0)).then_some(*connection))
        .expect("one connection owns the dealer seat");
    assert!(session.advance_time(MAHJONG_DEAL_INTERVAL).is_empty());
    session.advance_time(MAHJONG_DICE_INTERVAL - MAHJONG_DEAL_INTERVAL);
    let opened = session.game_view(PlayerId(0));
    assert!(matches!(
        opened.phase,
        MahjongPhaseView::Dealing { batch: 0 }
    ));
    assert!(opened.your_hand.is_empty());
    let first_batch = session.advance_time(MAHJONG_DEAL_INTERVAL);
    let dealer_snapshot = first_batch
        .iter()
        .find_map(|delivery| match &delivery.message.event {
            ServerEvent::GameSnapshot(GameSnapshot::Mahjong(snapshot))
                if delivery.recipient == dealer_connection =>
            {
                Some(snapshot)
            }
            _ => None,
        })
        .expect("the first real batch is broadcast to the dealer");
    assert!(matches!(
        dealer_snapshot.phase,
        MahjongPhaseView::Dealing { batch: 1 }
    ));
    assert_eq!(dealer_snapshot.wall_len, 140);
    assert_eq!(dealer_snapshot.your_hand.len(), 4);
    assert_eq!(dealer_snapshot.players[0].concealed_count, 4);
    finish_server_deal(&mut session);
    let finished = session.handle(
        dealer_connection,
        message(
            10,
            ClientCommand::Game(GameCommand::Mahjong(MahjongCommand::DeclareSelfDraw)),
        ),
    );
    assert!(finished.iter().any(|delivery| matches!(
        &delivery.message.event,
        ServerEvent::GameSnapshot(GameSnapshot::Mahjong(MahjongSnapshot {
            phase: MahjongPhaseView::Finished { .. },
            ..
        }))
    )));
    let MahjongPhaseView::Finished { result } = &session.game_view(PlayerId(0)).phase else {
        panic!("self draw finishes the single-hand match");
    };
    assert!(result.match_complete);
    assert_eq!(result.reference_changes.len(), 4);
    for player in &session.room.players {
        let stats = player.stats.games.mahjong.as_ref().unwrap();
        assert_eq!(stats.completed_games, 1);
        assert_eq!(stats.hands_played, 1);
        assert_eq!(stats.wins, u32::from(player.id == PlayerId(0)));
        assert_eq!(stats.self_draws, u32::from(player.id == PlayerId(0)));
        assert_eq!(stats.wins_with_turns, stats.wins);
        assert_eq!(stats.total_win_turns, u64::from(stats.wins));
        assert_eq!(
            stats.total_match_score,
            i64::from(result.match_scores[usize::from(player.id.0)])
        );
        assert_eq!(
            stats.total_reference_delta,
            i64::from(result.reference_changes[usize::from(player.id.0)].delta)
        );
    }

    let mut lobby_session = session.clone();
    let returned = lobby_session.handle(connections[1], message(19, ClientCommand::ReturnToLobby));
    assert!(lobby_session.game().is_none());
    assert!(
        returned
            .iter()
            .any(|delivery| matches!(delivery.message.event, ServerEvent::LobbySnapshot(_)))
    );

    for disconnect in [false, true] {
        let mut departed = session.clone();
        let host = departed.room.host_connection.unwrap();
        let missing = departed
            .room
            .players
            .iter()
            .find(|player| player.connection != host)
            .unwrap()
            .clone();
        for connection in connections {
            if connection != missing.connection {
                departed.handle(connection, message(20, ClientCommand::PlayAgain));
            }
        }
        assert!(matches!(
            departed.game().unwrap().phase(),
            MahjongPhase::Finished(_)
        ));
        if disconnect {
            departed.disconnect(missing.connection);
        } else {
            departed.handle(missing.connection, message(20, ClientCommand::LeaveRoom));
        }
        let snapshot = departed.game_view(PlayerId(0));
        assert!(matches!(snapshot.phase, MahjongPhaseView::RollingDice));
        assert_eq!(snapshot.players.len(), 4);
        let retained = snapshot
            .players
            .iter()
            .find(|player| player.player.id == missing.id)
            .unwrap();
        assert_eq!(Some(retained.seat), missing.seat);
        assert!(!retained.connected);
    }

    let original_match = session.match_id;
    let mut last = Vec::new();
    for connection in connections {
        last = session.handle(connection, message(20, ClientCommand::PlayAgain));
    }
    assert_ne!(session.match_id, original_match);
    assert!(last.iter().any(|delivery| matches!(
        &delivery.message.event,
        ServerEvent::GameSnapshot(GameSnapshot::Mahjong(MahjongSnapshot {
            phase: MahjongPhaseView::RollingDice,
            ..
        }))
    )));
    assert_eq!(
        session.game().expect("next hand started").sequence_index(),
        1
    );
}

#[test]
fn auto_flower_is_individual_and_retained_flowers_can_be_discarded_safely() {
    let mut deck = build_deck();
    for index in [0, 4] {
        let flower = deck
            .iter()
            .rposition(|tile| tile.kind().is_flower())
            .unwrap();
        deck.swap(index, flower);
    }
    let flower = deck[0];
    let other_flower = deck[4];
    let mut session = session_with_deal_order(deck);
    let dealer = ConnectionId(1);
    for index in 0..4 {
        session.handle(
            ConnectionId(index + 1),
            message(1, join_command(&format!("玩家{index}"), index + 1)),
        );
    }
    for (index, player) in session.room.players.iter_mut().enumerate() {
        player.seat = Some(SeatId(index as u8));
        player.ready = true;
    }
    session.handle(dealer, message(2, ClientCommand::StartGame));
    assert!(session.game_view(PlayerId(0)).your_auto_flower);

    let set_auto_flower = |enabled| {
        ClientCommand::Game(GameCommand::Mahjong(MahjongCommand::SetAutoFlower {
            enabled,
        }))
    };
    session.handle(dealer, message(3, set_auto_flower(false)));
    finish_server_deal(&mut session);
    let own = session.game_view(PlayerId(0));
    assert!(!own.your_auto_flower && own.your_hand.contains(&flower));
    let other = session.game_view(PlayerId(1));
    assert!(other.your_auto_flower && other.players[1].flowers.contains(&other_flower));

    session.handle(dealer, message(4, set_auto_flower(true)));
    assert!(matches!(
        session.game().unwrap().phase(),
        MahjongPhase::ReplacingFlower {
            player: PlayerId(0)
        }
    ));
    session.handle(dealer, message(5, set_auto_flower(false)));
    session.handle(
        dealer,
        message(
            6,
            ClientCommand::Game(GameCommand::Mahjong(MahjongCommand::Discard {
                tile: flower,
            })),
        ),
    );
    let game = session.game().unwrap();
    assert_eq!(game.discards().last().unwrap().tile, flower);
    assert_eq!(game.current_player(), PlayerId(1));
    assert!(matches!(game.phase(), MahjongPhase::Playing));
    assert!(MahjongBotObservation::from_game(game, PlayerId(1)).is_some());
}

#[test]
fn player_can_toggle_mahjong_auto_play_and_cancel_a_pending_action() {
    let mut session = MahjongSession::new(ROOM, 52300, MahjongRuleSet::default(), build_deck())
        .expect("standard wall is valid");
    let connections = [
        ConnectionId(210),
        ConnectionId(220),
        ConnectionId(230),
        ConnectionId(240),
    ];
    for (index, connection) in connections.into_iter().enumerate() {
        session.handle(
            connection,
            message(
                index as u64 + 1,
                join_command(&format!("玩家{index}"), index as u64 + 30),
            ),
        );
    }
    for (index, player) in session.room.players.iter_mut().enumerate() {
        player.seat = Some(SeatId(index as u8));
        player.ready = true;
    }
    session.handle(connections[0], message(10, ClientCommand::StartGame));
    finish_server_deal(&mut session);

    let set_auto_play = |enabled| {
        ClientCommand::Game(GameCommand::Mahjong(MahjongCommand::SetAutoPlay {
            enabled,
        }))
    };
    let enabled = session.handle(connections[0], message(11, set_auto_play(true)));
    assert!(enabled.iter().any(|delivery| {
        matches!(
            &delivery.message.event,
            ServerEvent::GameSnapshot(GameSnapshot::Mahjong(snapshot))
                if delivery.recipient == connections[1]
                    && snapshot.players[0].auto_play
        )
    }));
    assert!(session.advance_time(Duration::from_millis(999)).is_empty());

    let disabled = session.handle(connections[0], message(12, set_auto_play(false)));
    assert!(disabled.iter().any(|delivery| {
        matches!(
            &delivery.message.event,
            ServerEvent::GameSnapshot(GameSnapshot::Mahjong(snapshot))
                if delivery.recipient == connections[1]
                    && !snapshot.players[0].auto_play
        )
    }));
    assert!(session.advance_time(Duration::from_secs(1)).is_empty());
    assert!(session.game().unwrap().discards().is_empty());

    session.handle(connections[0], message(13, set_auto_play(true)));
    let before_action = session.revision();
    let drawn = session.game().unwrap().last_drawn().unwrap();
    assert!(!session.advance_time(Duration::from_secs(1)).is_empty());
    assert_ne!(session.revision(), before_action);
    assert_eq!(
        session.game().unwrap().discards().last().unwrap().tile,
        drawn
    );
}

#[test]
fn declared_ready_is_authoritative_public_and_round_trips_in_snapshots() {
    let mut session = session_with_deal_order(dealer_winning_deck());
    session.rules.declared_ready = true;
    for index in 0..4 {
        session.handle(
            ConnectionId(index + 1),
            message(1, join_command(&format!("玩家{index}"), index + 1)),
        );
    }
    for (index, player) in session.room.players.iter_mut().enumerate() {
        player.seat = Some(SeatId(index as u8));
        player.ready = true;
    }
    session.handle(ConnectionId(1), message(2, ClientCommand::StartGame));
    finish_server_deal(&mut session);
    let tile = session.game().unwrap().last_drawn().unwrap();
    assert!(
        session
            .game_view(PlayerId(0))
            .ready_discards
            .contains(&tile)
    );
    assert!(session.game_view(PlayerId(1)).ready_discards.is_empty());
    let deliveries = session.handle(
        ConnectionId(1),
        message(
            3,
            ClientCommand::Game(GameCommand::Mahjong(MahjongCommand::DeclareReady { tile })),
        ),
    );
    assert!(
        session
            .game()
            .unwrap()
            .player(PlayerId(0))
            .unwrap()
            .has_declared_ready()
    );
    for player in 0..4 {
        let snapshot = session.game_view(PlayerId(player));
        assert!(snapshot.players[0].declared_ready);
        assert!(snapshot.ready_discards.is_empty());
        assert!(
            snapshot
                .players
                .iter()
                .filter(|other| other.player.id != snapshot.you)
                .all(|other| other.revealed_hand.is_none())
        );
    }
    for connection in 1..=4 {
        assert_eq!(
            deliveries
                .iter()
                .filter(|delivery| {
                    delivery.recipient == ConnectionId(connection)
                        && matches!(
                            delivery.message.event,
                            ServerEvent::GameEvent(GameEvent::Mahjong(
                                MahjongEvent::ReadyDeclared {
                                    player: PlayerId(0)
                                }
                            ))
                        )
                })
                .count(),
            1,
        );
    }
    for delivery in deliveries {
        let frame = encode_frame(&delivery.message).unwrap();
        let decoded: ServerMessage = decode_frame(&frame).unwrap();
        assert_eq!(decoded, delivery.message);
    }
}

#[test]
fn automatic_ready_declaration_discards_and_emits_the_ready_event() {
    let mut deck = dealer_winning_deck();
    let miss = MahjongTileKind::suited(MahjongSuit::Characters, 9);
    let index = deck.iter().position(|tile| tile.kind() == miss).unwrap();
    deck.swap(52, index);
    let mut session = session_with_deal_order(deck);
    session.rules.declared_ready = true;
    for index in 0..4 {
        session.handle(
            ConnectionId(index + 1),
            message(1, join_command(&format!("玩家{index}"), index + 1)),
        );
    }
    for (index, player) in session.room.players.iter_mut().enumerate() {
        player.seat = Some(SeatId(index as u8));
        player.ready = true;
    }
    session.handle(ConnectionId(1), message(2, ClientCommand::StartGame));
    finish_server_deal(&mut session);
    session.room.players[0].is_bot = true;
    let game = session.game().unwrap();
    let tile = game.last_drawn().unwrap();
    assert_eq!(tile.kind(), miss);
    assert!(!game.legal_self_draw_available(PlayerId(0)).unwrap());
    let action = MahjongBotAction::DeclareReady(tile);
    let observation = MahjongBotObservation::from_game(game, PlayerId(0)).unwrap();
    // Inject the policy answer to exercise execution without a timed search.
    assert!(
        session
            .bot_decision
            .poll(MahjongBotInput::Rules(observation), action, move |_, _| {
                action
            })
            .is_none()
    );
    let deadline = Instant::now() + Duration::from_secs(5);
    let (events, _) = loop {
        if let Some(outcome) = session.play_automatic_action(PlayerId(0)) {
            break outcome;
        }
        assert!(Instant::now() < deadline, "bot answer must complete");
        thread::sleep(Duration::from_millis(1));
    };
    assert!(events.contains(&MahjongEvent::TileDiscarded {
        player: PlayerId(0),
        tile,
    }));
    assert!(events.contains(&MahjongEvent::ReadyDeclared {
        player: PlayerId(0),
    }));
    let game = session.game().unwrap();
    assert!(game.player(PlayerId(0)).unwrap().has_declared_ready());
    assert_eq!(game.discards().last().unwrap().tile, tile);
}

#[test]
fn fan_feedback_is_private_and_gameplay_facts_have_stable_distinct_sequences() {
    let mut session =
        MahjongSession::new(ROOM, 52300, MahjongRuleSet::default(), build_deck()).unwrap();
    for index in 0..4 {
        session.handle(
            ConnectionId(index + 1),
            message(1, join_command(&format!("玩家{index}"), index + 1)),
        );
    }
    let match_id = MatchId([7; 16]);
    session.match_id = Some(match_id);
    session.room.bump_revision();
    let feedback = MahjongEvent::WinUnavailable {
        player: PlayerId(2),
        points_without_flowers: 7,
    };
    let public = MahjongEvent::FalseWin {
        player: PlayerId(1),
        deltas: [10, -30, 10, 10],
    };
    let first = session.broadcast_events(vec![feedback.clone(), public.clone()]);
    let second = session.broadcast_events(vec![feedback, public]);
    let private = first
        .iter()
        .filter(|delivery| {
            matches!(
                delivery.message.event,
                ServerEvent::GameEvent(GameEvent::Mahjong(MahjongEvent::WinUnavailable { .. }))
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(private.len(), 1);
    assert_eq!(private[0].recipient, ConnectionId(3));
    let context = private[0].message.game_context.unwrap();
    assert_eq!(context.match_id, match_id);
    let public_context = first
        .iter()
        .find(|delivery| {
            matches!(
                delivery.message.event,
                ServerEvent::GameEvent(GameEvent::Mahjong(MahjongEvent::FalseWin { .. }))
            )
        })
        .unwrap()
        .message
        .game_context
        .unwrap();
    assert!(public_context.sequence > context.sequence);
    assert_eq!(
        first
            .iter()
            .map(|delivery| delivery.message.game_context)
            .collect::<Vec<_>>(),
        second
            .iter()
            .map(|delivery| delivery.message.game_context)
            .collect::<Vec<_>>()
    );
    for delivery in first {
        let frame = encode_frame(&delivery.message).unwrap();
        let decoded: ServerMessage = decode_frame(&frame).unwrap();
        assert_eq!(decoded, delivery.message);
    }
}
