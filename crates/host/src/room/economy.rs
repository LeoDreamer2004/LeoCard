use super::RoomSession;
use crate::{ConnectionId, Delivery};
use leocard_protocol::{PlayerViolation, PublicEconomy, RejectReason, RequestId, ServerEvent};

impl RoomSession {
    pub(crate) fn publish_economy(
        &mut self,
        connection: ConnectionId,
        request: RequestId,
        economy: PublicEconomy,
    ) -> Result<Vec<Delivery>, RejectReason> {
        let player = self
            .participants_mut()
            .find(|player| player.connection == connection && !player.left)
            .ok_or(RejectReason::Player(PlayerViolation::NotJoined))?;
        let id = player.id;
        let event = ServerEvent::EconomyChanged {
            player: id,
            economy,
        };
        if player.public_profile.economy == economy {
            return Ok(vec![self.delivery(connection, Some(request), event)]);
        }
        player.public_profile.economy = economy;
        self.bump_revision();
        Ok(self.broadcast_event(Some((connection, request)), event))
    }
}
