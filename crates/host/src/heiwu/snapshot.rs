use super::HeiwuSession;
use crate::features::GameSnapshotView;
use leocard_game_common::PlayerId;
use leocard_protocol::{HeiwuPlayerView, HeiwuResultView, HeiwuSnapshot};

impl GameSnapshotView for HeiwuSession {
    type Snapshot = HeiwuSnapshot;

    fn game_view(&self, recipient: PlayerId) -> Self::Snapshot {
        let game = self.game.as_ref().expect("active round");
        let viewer = self.order.iter().position(|id| *id == recipient);
        let hand = viewer.map_or_else(Vec::new, |seat| game.hand(seat).to_vec());
        HeiwuSnapshot {
            match_id: self.match_id.expect("active match"),
            you: recipient,
            host: self.room.host_player_id().expect("room host"),
            dealer: self.order[game.dealer()],
            visible_black_five: game.visible_black_five(viewer).map(|seat| self.order[seat]),
            host_port: self.room.host_port,
            rules: self.rules,
            players: self
                .order
                .iter()
                .enumerate()
                .map(|(seat, id)| {
                    let participant = self
                        .room
                        .players
                        .iter()
                        .find(|player| player.id == *id)
                        .expect("round participant");
                    let public = participant.public_metadata();
                    HeiwuPlayerView {
                        player: public.player,
                        seat: public.seat.expect("round seat"),
                        connected: public.connected,
                        ready: public.ready,
                        auto_play: participant.auto_play,
                        remaining: game.hand(seat).len() as u8,
                        trick_action: game.trick_action(seat).cloned(),
                    }
                })
                .collect(),
            hand,
            played: game.played().to_vec(),
            current_player: game.current().map(|seat| self.order[seat]),
            leading: game
                .leading()
                .map(|(seat, cards)| (self.order[seat], cards.to_vec())),
            result: game.result().map(|(outcome, seat)| HeiwuResultView {
                outcome,
                black_five: self.order[seat],
                next_dealer: self.order[game.next_dealer().expect("finished round")],
                finish_order: game
                    .finish_order()
                    .iter()
                    .map(|&seat| self.order[seat])
                    .collect(),
            }),
        }
    }
}
