use super::*;
use leocard_doudizhu::{DoudizhuAction, DoudizhuMode, DoudizhuRuleSet};
use leocard_guandan::GuandanAction;
use leocard_heiwu::HeiwuAction;
use leocard_mahjong_link::MahjongLinkAction;
use leocard_protocol::{
    DoudizhuCommand, DrawGuessCommand, GameCommand, GuandanCommand, HeiwuCommand, MahjongCommand,
    MahjongLinkCommand, McGuessCommand, QiGui523Command, ShengjiCommand, ShengjiPhaseView,
    StatsChange, TexasCommand, UnoCommand,
};
use leocard_qigui523::QiGuiRuleSet;
use leocard_texas_holdem::TexasAction;
use leocard_uno::UnoColor;

fn rules() -> [GameRules; 10] {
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
    ]
}

fn decision(snapshot: &GameSnapshot) -> GameCommand {
    match snapshot {
        GameSnapshot::DrawGuess(s) => DrawGuessCommand::ChooseWord {
            turn: s.state.turn,
            choice: 0,
        }
        .into(),
        GameSnapshot::QiGui523(s) => QiGui523Command::PlayCards {
            cards: vec![s.starting_card.card],
        }
        .into(),
        GameSnapshot::Texas(_) => TexasCommand::Act {
            action: TexasAction::Fold,
        }
        .into(),
        GameSnapshot::Shengji(s) => {
            assert!(matches!(s.phase, ShengjiPhaseView::BiddingGrace { .. }));
            ShengjiCommand::ConfirmBidPass.into()
        }
        GameSnapshot::Uno(s) => {
            if s.current_color.is_none() {
                UnoCommand::ChooseInitialColor {
                    color: UnoColor::Red,
                }
                .into()
            } else if s.pending_draw > 0 {
                UnoCommand::AcceptDrawPenalty.into()
            } else if s.pending_skip > 0 {
                UnoCommand::ResolveSkip.into()
            } else {
                UnoCommand::DrawCard.into()
            }
        }
        GameSnapshot::Mahjong(s) => MahjongCommand::Discard {
            tile: s.your_hand[0],
        }
        .into(),
        GameSnapshot::McGuess(_) => McGuessCommand::Skip.into(),
        GameSnapshot::Blackjack(_) => BlackjackCommand::Act {
            action: BlackjackAction::Bet { amount: 2 },
        }
        .into(),
        GameSnapshot::Doudizhu(_) => DoudizhuCommand::Act(DoudizhuAction::Bid(1)).into(),
        GameSnapshot::Guandan(s) => {
            GuandanCommand::Act(GuandanAction::Play(vec![s.your_hand[0]])).into()
        }
        GameSnapshot::Heiwu(s) => HeiwuCommand::Act(HeiwuAction::Play(vec![s.hand[0]])).into(),
        GameSnapshot::MahjongLink(_) => MahjongLinkCommand::Act {
            action: MahjongLinkAction::Pass,
        }
        .into(),
    }
}

#[test]
fn all_ten_dispatchers_record_only_the_required_human_and_publish_committed_stats() {
    for rules in rules() {
        let mut table = Table::new_for(rules);
        let mut view = table.view();
        // Deal/reveal animations are not decisions. Progress in small steps so that
        // simultaneous confirmation windows are observed before their timeout.
        for _ in 0..500 {
            if !view.1.clocks.is_empty() {
                break;
            }
            table.session.advance_time(Duration::from_millis(100));
            view = table.view();
        }
        assert!(
            !view.1.clocks.is_empty(),
            "no decision for {:?}",
            view.0.kind()
        );
        let kind = view.0.kind();
        let actor = view.1.clocks[0].player;
        let (connection, (snapshot, timing)) = (1..=4)
            .map(|connection| (connection, table.view_for(connection)))
            .find(|(_, (snapshot, _))| snapshot.you() == actor)
            .unwrap();
        let command = decision(&snapshot);
        let before = timing
            .clocks
            .into_iter()
            .find(|c| c.player == actor)
            .unwrap()
            .elapsed_millis;
        table.session.advance_time(Duration::from_millis(750));
        let accepted = table.send(connection, ClientCommand::Game(command));
        assert!(
            !accepted
                .iter()
                .any(|d| matches!(d.message.event, ServerEvent::Rejected { .. })),
            "{kind:?}: {accepted:?}"
        );
        // Each recipient gets the actor's updated game statistics once with the accepted action.
        for recipient in 1..=4 {
            let mut updates = accepted
                .iter()
                .filter(|d| d.recipient == ConnectionId(recipient))
                .flat_map(|d| &d.message.stats)
                .filter(|u| u.player == actor);
            let mut stats = PlayerStats::default();
            let update = updates.next().unwrap();
            assert!(!matches!(update.change, StatsChange::Full(_)));
            stats.apply(update.change.clone());
            assert!(updates.next().is_none());
            let stats = stats.games.action_time(kind);
            assert_eq!(
                (
                    stats.total_millis,
                    stats.completed_actions,
                    stats.longest_millis
                ),
                (before + 750, 1, before + 750),
                "{kind:?}"
            );
        }
        let (snapshot, clocks) = table.view();
        for player in snapshot.players() {
            let stats = table.stats[&player.id].games.action_time(kind);
            assert_eq!(
                stats.completed_actions,
                u64::from(player.id == actor),
                "{kind:?}"
            );
        }
        if let Some(next) = clocks.clocks.iter().find(|c| c.player == actor) {
            assert_eq!(
                next.elapsed_millis, 0,
                "same actor starts a new decision in {kind:?}"
            );
        }
    }
}

#[test]
fn simultaneous_shengji_confirmations_keep_other_players_elapsed_windows() {
    let mut table = Table::new_for(GameRules::Shengji(Default::default()));
    for _ in 0..500 {
        if table.view().1.clocks.len() == 4 {
            break;
        }
        table.session.advance_time(Duration::from_millis(100));
    }
    let initial = table.view().1;
    assert_eq!(initial.clocks.len(), 4);
    let first = initial.clocks[0];
    let second = initial.clocks[1];
    table.session.advance_time(Duration::from_millis(500));
    table.send(
        u64::from(first.player.0) + 1,
        ClientCommand::Game(ShengjiCommand::ConfirmBidPass.into()),
    );
    let next = table.view().1;
    assert_eq!(next.clocks.len(), 3);
    assert_eq!(
        next.clocks
            .iter()
            .find(|c| c.player == second.player)
            .unwrap()
            .elapsed_millis,
        second.elapsed_millis + 500
    );
    table.session.advance_time(Duration::from_millis(750));
    table.send(
        u64::from(second.player.0) + 1,
        ClientCommand::Game(ShengjiCommand::ConfirmBidPass.into()),
    );
    let stats = table.stats[&second.player]
        .games
        .action_time(GameKind::Shengji);
    assert_eq!(
        (stats.total_millis, stats.completed_actions),
        (second.elapsed_millis + 1250, 1)
    );
}
