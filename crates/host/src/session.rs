use crate::lifecycle::HostedGameLifecycle;
use crate::{
    BlackjackSession, ConnectionId, Delivery, DoudizhuSession, DrawGuessSession, GuandanSession,
    HeiwuSession, HostError, MahjongLinkSession, MahjongSession, McGuessSession, QiGui523Session,
    ShengjiSession, TexasSession, UnoSession,
};
use leocard_blackjack::{BlackjackCard, BlackjackRuleSet, build_shoe};
use leocard_doudizhu::{DoudizhuCard, DoudizhuRuleSet};
use leocard_draw_guess::DrawGuessRuleSet;
use leocard_guandan::{GuandanCard, GuandanRuleSet};
use leocard_heiwu::{HeiwuCard, HeiwuRuleSet};
use leocard_mahjong::{MahjongRuleSet, MahjongTile};
use leocard_mahjong_link::MahjongLinkRuleSet;
use leocard_mc_guess::McGuessRuleSet;
use leocard_protocol::{
    ActionTimingSnapshot, ClientCommand, ClientMessage, GameKind, GameRules, PROTOCOL_VERSION,
    Revision, RoomId, RoomInfo, ServerEvent, ServerMessage,
};
use leocard_qigui523::{QiGuiCard, QiGuiRuleSet, build_deck};
use leocard_shengji::{ShengjiCard, ShengjiRuleSet, build_deck_for};
use leocard_texas_holdem::{TexasCard, TexasRuleSet};
use leocard_uno::{UnoCard, UnoRuleSet, build_deck_for_rules};
use std::time::Duration;

/// 创建统一房主会话所需的具体游戏后端配置。
#[derive(Clone, Debug)]
pub enum GameSetup {
    DrawGuess {
        host_port: u16,
        rules: DrawGuessRuleSet,
    },
    Heiwu {
        host_port: u16,
        rules: HeiwuRuleSet,
        shuffled_deck: Vec<HeiwuCard>,
    },
    Doudizhu {
        host_port: u16,
        rules: DoudizhuRuleSet,
        shuffled_deck: Vec<DoudizhuCard>,
    },
    Guandan {
        host_port: u16,
        rules: GuandanRuleSet,
        shuffled_deck: Vec<GuandanCard>,
    },
    Blackjack {
        host_port: u16,
        rules: BlackjackRuleSet,
        shuffled_shoe: Vec<BlackjackCard>,
    },
    MahjongLink {
        host_port: u16,
        rules: MahjongLinkRuleSet,
    },
    McGuess {
        host_port: u16,
        rules: McGuessRuleSet,
    },
    QiGui523 {
        host_port: u16,
        rules: QiGuiRuleSet,
        shuffled_deck: Vec<QiGuiCard>,
    },
    Texas {
        host_port: u16,
        rules: TexasRuleSet,
        shuffled_deck: Vec<TexasCard>,
    },
    Shengji {
        host_port: u16,
        rules: ShengjiRuleSet,
        shuffled_deck: Vec<ShengjiCard>,
    },
    Uno {
        host_port: u16,
        rules: UnoRuleSet,
        shuffled_deck: Vec<UnoCard>,
    },
    Mahjong {
        host_port: u16,
        rules: MahjongRuleSet,
        shuffled_deck: Vec<MahjongTile>,
    },
}

impl GameSetup {
    pub fn shuffled(host_port: u16, rules: GameRules) -> Self {
        match rules {
            GameRules::DrawGuess(rules) => Self::DrawGuess { host_port, rules },
            GameRules::Heiwu(rules) => {
                let mut shuffled_deck = leocard_heiwu::build_deck();
                fastrand::shuffle(&mut shuffled_deck);
                Self::Heiwu {
                    host_port,
                    rules,
                    shuffled_deck,
                }
            }
            GameRules::Doudizhu(rules) => {
                let mut shuffled_deck = leocard_doudizhu::build_deck(rules.mode);
                fastrand::shuffle(&mut shuffled_deck);
                Self::Doudizhu {
                    host_port,
                    rules,
                    shuffled_deck,
                }
            }
            GameRules::Guandan(rules) => {
                let mut shuffled_deck = leocard_guandan::build_deck();
                fastrand::shuffle(&mut shuffled_deck);
                Self::Guandan {
                    host_port,
                    rules,
                    shuffled_deck,
                }
            }
            GameRules::Blackjack(rules) => {
                let mut shuffled_shoe = build_shoe();
                fastrand::shuffle(&mut shuffled_shoe);
                Self::Blackjack {
                    host_port,
                    rules,
                    shuffled_shoe,
                }
            }
            GameRules::MahjongLink(rules) => Self::MahjongLink { host_port, rules },
            GameRules::McGuess(rules) => Self::McGuess { host_port, rules },
            GameRules::QiGui523(rules) => {
                let mut shuffled_deck = build_deck(rules.deck_count);
                fastrand::shuffle(&mut shuffled_deck);
                Self::QiGui523 {
                    host_port,
                    rules,
                    shuffled_deck,
                }
            }
            GameRules::Texas(rules) => {
                let mut shuffled_deck = leocard_texas_holdem::build_deck(rules.short_deck);
                fastrand::shuffle(&mut shuffled_deck);
                Self::Texas {
                    host_port,
                    rules,
                    shuffled_deck,
                }
            }
            GameRules::Shengji(rules) => {
                let mut shuffled_deck = build_deck_for(rules.deck_count);
                fastrand::shuffle(&mut shuffled_deck);
                Self::Shengji {
                    host_port,
                    rules,
                    shuffled_deck,
                }
            }
            GameRules::Uno(rules) => {
                let mut shuffled_deck = build_deck_for_rules(rules);
                fastrand::shuffle(&mut shuffled_deck);
                Self::Uno {
                    host_port,
                    rules,
                    shuffled_deck,
                }
            }
            GameRules::Mahjong(rules) => {
                let mut shuffled_deck = leocard_mahjong::build_deck();
                fastrand::shuffle(&mut shuffled_deck);
                Self::Mahjong {
                    host_port,
                    rules,
                    shuffled_deck,
                }
            }
        }
    }

    pub const fn kind(&self) -> GameKind {
        match self {
            Self::DrawGuess { .. } => GameKind::DrawGuess,
            Self::QiGui523 { .. } => GameKind::QiGui523,
            Self::Texas { .. } => GameKind::Texas,
            Self::Shengji { .. } => GameKind::Shengji,
            Self::Uno { .. } => GameKind::Uno,
            Self::Mahjong { .. } => GameKind::Mahjong,
            Self::McGuess { .. } => GameKind::McGuess,
            Self::Blackjack { .. } => GameKind::Blackjack,
            Self::Doudizhu { .. } => GameKind::Doudizhu,
            Self::Guandan { .. } => GameKind::Guandan,
            Self::MahjongLink { .. } => GameKind::MahjongLink,
            Self::Heiwu { .. } => GameKind::Heiwu,
        }
    }
}

/// TCP 层面对的统一游戏会话路由。
#[derive(Clone, Debug)]
pub enum HostSession {
    DrawGuess(Box<DrawGuessSession>),
    Doudizhu(Box<DoudizhuSession>),
    Guandan(Box<GuandanSession>),
    Blackjack(Box<BlackjackSession>),
    QiGui523(Box<QiGui523Session>),
    Texas(Box<TexasSession>),
    Shengji(Box<ShengjiSession>),
    Uno(Box<UnoSession>),
    Mahjong(Box<MahjongSession>),
    McGuess(Box<McGuessSession>),
    MahjongLink(Box<MahjongLinkSession>),
    Heiwu(Box<HeiwuSession>),
}

trait HostBackend {
    fn game_kind(&self) -> GameKind;

    fn room_id(&self) -> RoomId;

    fn revision(&self) -> Revision;

    fn is_current_connection(&self, connection: ConnectionId) -> bool;

    fn is_closed(&self) -> bool;

    fn heartbeat(&self) -> Vec<Delivery>;

    fn action_timing(&self) -> Option<ActionTimingSnapshot>;

    fn room_info(&self) -> Option<RoomInfo>;

    fn advance_time(&mut self, elapsed: Duration) -> Vec<Delivery>;

    fn handle(&mut self, connection: ConnectionId, message: ClientMessage) -> Vec<Delivery>;

    fn disconnect(&mut self, connection: ConnectionId) -> Vec<Delivery>;
}

macro_rules! impl_host_backend {
    ($session:ty, $kind:ident) => {
        impl HostBackend for $session {
            fn game_kind(&self) -> GameKind {
                GameKind::$kind
            }

            fn room_id(&self) -> RoomId {
                <$session>::room_id(self)
            }

            fn revision(&self) -> Revision {
                <$session>::revision(self)
            }

            fn is_current_connection(&self, connection: ConnectionId) -> bool {
                <$session>::is_current_connection(self, connection)
            }

            fn is_closed(&self) -> bool {
                <$session>::is_closed(self)
            }

            fn heartbeat(&self) -> Vec<Delivery> {
                <$session>::heartbeat(self)
            }

            fn action_timing(&self) -> Option<ActionTimingSnapshot> {
                HostedGameLifecycle::room(self).action_timing.snapshot()
            }

            fn room_info(&self) -> Option<RoomInfo> {
                HostedGameLifecycle::room_info(self)
            }

            fn advance_time(&mut self, elapsed: Duration) -> Vec<Delivery> {
                let mut deliveries = <$session>::advance_time(self, elapsed);
                self.room_mut().advance_leave_vote(elapsed, &mut deliveries);
                self.room_mut().attach_stats(&mut deliveries, None);
                deliveries
            }

            fn handle(
                &mut self,
                connection: ConnectionId,
                message: ClientMessage,
            ) -> Vec<Delivery> {
                let snapshot =
                    matches!(message.command, ClientCommand::RequestSnapshot).then_some(connection);
                let mut deliveries = <$session>::handle(self, connection, message);
                self.room_mut().attach_stats(&mut deliveries, snapshot);
                deliveries
            }

            fn disconnect(&mut self, connection: ConnectionId) -> Vec<Delivery> {
                let mut deliveries = <$session>::disconnect(self, connection);
                self.room_mut().attach_stats(&mut deliveries, None);
                deliveries
            }
        }
    };
}

impl_host_backend!(QiGui523Session, QiGui523);
impl_host_backend!(TexasSession, Texas);
impl_host_backend!(ShengjiSession, Shengji);
impl_host_backend!(UnoSession, Uno);
impl_host_backend!(MahjongSession, Mahjong);
impl_host_backend!(McGuessSession, McGuess);
impl_host_backend!(BlackjackSession, Blackjack);
impl_host_backend!(DoudizhuSession, Doudizhu);
impl_host_backend!(GuandanSession, Guandan);
impl_host_backend!(MahjongLinkSession, MahjongLink);
impl_host_backend!(DrawGuessSession, DrawGuess);
impl_host_backend!(HeiwuSession, Heiwu);

impl HostSession {
    pub fn new(room_id: RoomId, setup: GameSetup) -> Result<Self, HostError> {
        match setup {
            GameSetup::DrawGuess { host_port, rules } => {
                DrawGuessSession::new(room_id, host_port, rules)
                    .map(Box::new)
                    .map(Self::DrawGuess)
            }
            GameSetup::Heiwu {
                host_port,
                rules,
                shuffled_deck,
            } => HeiwuSession::new(room_id, host_port, rules, shuffled_deck)
                .map(Box::new)
                .map(Self::Heiwu),
            GameSetup::Doudizhu {
                host_port,
                rules,
                shuffled_deck,
            } => DoudizhuSession::new(room_id, host_port, rules, shuffled_deck)
                .map(Box::new)
                .map(Self::Doudizhu),
            GameSetup::Guandan {
                host_port,
                rules,
                shuffled_deck,
            } => GuandanSession::new(room_id, host_port, rules, shuffled_deck)
                .map(Box::new)
                .map(Self::Guandan),
            GameSetup::Blackjack {
                host_port,
                rules,
                shuffled_shoe,
            } => BlackjackSession::new(room_id, host_port, rules, shuffled_shoe)
                .map(Box::new)
                .map(Self::Blackjack),
            GameSetup::MahjongLink { host_port, rules } => {
                let mut deck = leocard_mahjong_link::build_deck();
                fastrand::shuffle(&mut deck);
                MahjongLinkSession::new(room_id, host_port, rules, deck)
                    .map(Box::new)
                    .map(Self::MahjongLink)
            }
            GameSetup::McGuess { host_port, rules } => Ok(Self::McGuess(Box::new(
                McGuessSession::new(room_id, host_port, rules),
            ))),
            GameSetup::QiGui523 {
                host_port,
                rules,
                shuffled_deck,
            } => QiGui523Session::new(room_id, host_port, rules, shuffled_deck)
                .map(Box::new)
                .map(Self::QiGui523),
            GameSetup::Texas {
                host_port,
                rules,
                shuffled_deck,
            } => TexasSession::new(room_id, host_port, rules, shuffled_deck)
                .map(Box::new)
                .map(Self::Texas),
            GameSetup::Shengji {
                host_port,
                rules,
                shuffled_deck,
            } => ShengjiSession::new(room_id, host_port, rules, shuffled_deck)
                .map(Box::new)
                .map(Self::Shengji),
            GameSetup::Uno {
                host_port,
                rules,
                shuffled_deck,
            } => UnoSession::new(room_id, host_port, rules, shuffled_deck)
                .map(Box::new)
                .map(Self::Uno),
            GameSetup::Mahjong {
                host_port,
                rules,
                shuffled_deck,
            } => MahjongSession::new(room_id, host_port, rules, shuffled_deck)
                .map(Box::new)
                .map(Self::Mahjong),
        }
    }

    fn backend(&self) -> &dyn HostBackend {
        match self {
            Self::DrawGuess(session) => session.as_ref(),
            Self::QiGui523(session) => session.as_ref(),
            Self::Texas(session) => session.as_ref(),
            Self::Shengji(session) => session.as_ref(),
            Self::Uno(session) => session.as_ref(),
            Self::Mahjong(session) => session.as_ref(),
            Self::McGuess(session) => session.as_ref(),
            Self::Blackjack(session) => session.as_ref(),
            Self::Doudizhu(session) => session.as_ref(),
            Self::Guandan(session) => session.as_ref(),
            Self::MahjongLink(session) => session.as_ref(),
            Self::Heiwu(session) => session.as_ref(),
        }
    }

    fn backend_mut(&mut self) -> &mut dyn HostBackend {
        match self {
            Self::DrawGuess(session) => session.as_mut(),
            Self::QiGui523(session) => session.as_mut(),
            Self::Texas(session) => session.as_mut(),
            Self::Shengji(session) => session.as_mut(),
            Self::Uno(session) => session.as_mut(),
            Self::Mahjong(session) => session.as_mut(),
            Self::McGuess(session) => session.as_mut(),
            Self::Blackjack(session) => session.as_mut(),
            Self::Doudizhu(session) => session.as_mut(),
            Self::Guandan(session) => session.as_mut(),
            Self::MahjongLink(session) => session.as_mut(),
            Self::Heiwu(session) => session.as_mut(),
        }
    }

    pub fn game_kind(&self) -> GameKind {
        self.backend().game_kind()
    }

    pub fn room_id(&self) -> RoomId {
        self.backend().room_id()
    }

    pub fn revision(&self) -> Revision {
        self.backend().revision()
    }

    pub fn is_current_connection(&self, connection: ConnectionId) -> bool {
        self.backend().is_current_connection(connection)
    }

    pub fn is_closed(&self) -> bool {
        self.backend().is_closed()
    }

    pub fn room_info(&self) -> Option<RoomInfo> {
        self.backend().room_info()
    }

    pub fn heartbeat(&self) -> Vec<Delivery> {
        self.backend().heartbeat()
    }

    pub fn advance_time(&mut self, elapsed: Duration) -> Vec<Delivery> {
        self.backend_mut().advance_time(elapsed)
    }

    pub fn handle(&mut self, connection: ConnectionId, message: ClientMessage) -> Vec<Delivery> {
        if matches!(&message.command, ClientCommand::RequestRoomInfo)
            && message.protocol_version == PROTOCOL_VERSION
            && message.room_id == self.room_id()
        {
            return vec![Delivery {
                recipient: connection,
                message: ServerMessage {
                    stats: Vec::new(),
                    action_timing: None,
                    protocol_version: PROTOCOL_VERSION,
                    room_id: self.room_id(),
                    revision: self.revision(),
                    in_reply_to: Some(message.request_id),
                    game_context: None,
                    event: ServerEvent::RoomInfo(self.room_info()),
                },
            }];
        }
        if matches!(&message.command, ClientCommand::Ping) {
            return vec![Delivery {
                recipient: connection,
                message: ServerMessage {
                    stats: Vec::new(),
                    action_timing: self.backend().action_timing(),
                    game_context: None,
                    protocol_version: PROTOCOL_VERSION,
                    room_id: self.room_id(),
                    revision: self.revision(),
                    in_reply_to: None,
                    event: ServerEvent::Heartbeat,
                },
            }];
        }
        self.backend_mut().handle(connection, message)
    }

    pub fn disconnect(&mut self, connection: ConnectionId) -> Vec<Delivery> {
        self.backend_mut().disconnect(connection)
    }
}
