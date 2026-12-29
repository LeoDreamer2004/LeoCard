use super::{Participant, RoomSession};
use crate::{ConnectionId, Delivery};
use leocard_protocol::{ServerEvent, StatsUpdate};

impl Participant {
    fn collect_stats(&mut self, changes: &mut Vec<StatsUpdate>) {
        // 开局可能按座位重新编号，旁观者入座也会更换 ID。
        if let Some((id, previous)) = self.published_stats.as_deref_mut()
            && *id == self.id
        {
            if self.stats != *previous {
                self.stats.changes_since(self.id, previous, changes);
                previous.clone_from(&self.stats);
            }
        } else {
            changes.push(StatsUpdate::full(self.id, &self.stats));
            self.published_stats = Some(Box::new((self.id, self.stats.clone())));
        }
    }
}

impl RoomSession {
    // 在计时和结算都完成之后取差量，同一接收者的一批消息只附带一次。
    pub(crate) fn attach_stats(
        &mut self,
        deliveries: &mut Vec<Delivery>,
        snapshot: Option<ConnectionId>,
    ) {
        if deliveries.is_empty() {
            return;
        }
        let mut changes = Vec::new();
        for player in self.participants_mut().filter(|p| !p.left) {
            player.collect_stats(&mut changes);
        }
        if changes.is_empty()
            && snapshot.is_none()
            && !deliveries
                .iter()
                .any(|d| matches!(d.message.event, ServerEvent::Joined { .. }))
        {
            return;
        }
        for participant in self.active_participants() {
            let recipient = participant.connection;
            // 先更新身份或座位，再读取该编号的统计。
            let packet = deliveries
                .iter_mut()
                .filter(|d| d.recipient == recipient)
                .max_by_key(|d| match d.message.event {
                    ServerEvent::Joined { .. } => 2,
                    ServerEvent::GameSnapshot(_) | ServerEvent::LobbySnapshot(_) => 1,
                    _ => 0,
                });
            let full = packet.as_ref().is_some_and(|d| {
                matches!(d.message.event, ServerEvent::Joined { .. })
                    || (snapshot == Some(recipient)
                        && !matches!(d.message.event, ServerEvent::Rejected { .. }))
            });
            let updates = if full {
                self.participants()
                    .filter(|p| !p.left)
                    .map(|p| StatsUpdate::full(p.id, &p.stats))
                    .collect()
            } else if changes.is_empty() {
                continue;
            } else {
                changes.clone()
            };
            if let Some(packet) = packet {
                packet.message.stats = updates;
            } else {
                let mut packet = self.delivery(recipient, None, ServerEvent::Heartbeat);
                packet.message.stats = updates;
                deliveries.push(packet);
            }
        }
    }
}
