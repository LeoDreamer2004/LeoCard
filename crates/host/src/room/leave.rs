//! 局中协商退出。投票只决定发起人能否免罚离场，牌局照常进行。

use super::RoomSession;
use crate::lifecycle::HostedGameLifecycle;
use crate::{ConnectionId, Delivery};
use leocard_protocol::{
    LeaveVoteSnapshot, RejectReason, RequestId, Revision, RoomViolation, ServerEvent,
};
use std::time::Duration;

const VOTE_SECONDS: u8 = 30;

#[derive(Clone, Debug)]
pub(super) struct LeaveVote {
    pub(super) snapshot: LeaveVoteSnapshot,
    request: RequestId,
    remaining: Duration,
}

fn unavailable(room: &RoomSession, connection: ConnectionId, request: RequestId) -> Vec<Delivery> {
    room.reject(
        connection,
        request,
        RejectReason::Room(RoomViolation::LeaveVoteUnavailable),
    )
}

/// 主动离场才检查逃跑。协商通过与房主踢人直接走原有离场流程。
pub(crate) fn leave_room<S: HostedGameLifecycle>(
    session: &mut S,
    connection: ConnectionId,
    request: RequestId,
) -> Vec<Delivery> {
    let mut deliveries = Vec::new();
    if session.game_started()
        && session.room().host_connection != Some(connection)
        && let Some(player) = session.room().player_id(connection)
    {
        let game = session.game_snapshot(player);
        deliveries = session.room_mut().settle_escape(&game, player);
    }
    deliveries.extend(session.leave_room(connection, request));
    deliveries
}

pub(crate) fn request<S: HostedGameLifecycle>(
    session: &mut S,
    connection: ConnectionId,
    request: RequestId,
) -> Vec<Delivery> {
    let room = session.room();
    let Some(requester) = room.player_id(connection) else {
        return unavailable(room, connection, request);
    };
    if room.host_connection == Some(connection)
        || !session.game_started()
        || session.game_snapshot(requester).settlement().is_some()
    {
        return unavailable(room, connection, request);
    }
    if room.leave_vote.is_some() {
        return room.reject(
            connection,
            request,
            RejectReason::Room(RoomViolation::LeaveVoteInProgress),
        );
    }
    let votes = room
        .players
        .iter()
        .filter(|p| !p.left && !p.is_bot)
        .map(|p| (p.id, (p.id == requester).then_some(true)))
        .collect();
    let room = session.room_mut();
    room.bump_revision();
    room.leave_vote = Some(LeaveVote {
        snapshot: LeaveVoteSnapshot {
            id: room.revision,
            requester,
            votes,
            seconds_left: VOTE_SECONDS,
        },
        request,
        remaining: Duration::from_secs(u64::from(VOTE_SECONDS)),
    });
    room.broadcast_moderation(Some((connection, request)))
}

pub(crate) fn vote<S: HostedGameLifecycle>(
    session: &mut S,
    connection: ConnectionId,
    request: RequestId,
    id: Revision,
    agree: bool,
) -> Vec<Delivery> {
    let room = session.room_mut();
    let Some(player) = room.player_id(connection) else {
        return unavailable(room, connection, request);
    };
    let Some(poll) = room
        .leave_vote
        .as_mut()
        .filter(|poll| poll.snapshot.id == id)
    else {
        return unavailable(room, connection, request);
    };
    let vote = &mut poll.snapshot;
    let Some((_, answer)) = vote.votes.iter_mut().find(|(voter, _)| *voter == player) else {
        return unavailable(room, connection, request);
    };
    if answer.is_some() {
        return unavailable(room, connection, request);
    }
    *answer = Some(agree);
    let passed = vote.approvals() >= vote.required();
    let possible = vote
        .votes
        .iter()
        .filter(|(_, answer)| *answer != Some(false))
        .count();
    let failed = possible < vote.required();
    room.bump_revision();
    if passed {
        let poll = room.leave_vote.take().unwrap();
        if let Some(requester) = room
            .players
            .iter()
            .find(|p| p.id == poll.snapshot.requester && !p.left)
        {
            let target = requester.connection;
            return session.leave_room(target, poll.request);
        }
    }
    if failed {
        return room.fail_leave_vote("同意人数未过半，你仍在房间中。");
    }
    room.broadcast_moderation(Some((connection, request)))
}

impl RoomSession {
    fn fail_leave_vote(&mut self, message: &str) -> Vec<Delivery> {
        let poll = self.leave_vote.take().unwrap();
        let mut deliveries = self.broadcast_moderation(None);
        if let Some(player) = self
            .active_participants()
            .find(|p| p.id == poll.snapshot.requester)
        {
            deliveries.push(self.delivery(
                player.connection,
                None,
                ServerEvent::Notice {
                    title: "协商退出未通过".to_owned(),
                    message: message.to_owned(),
                },
            ));
        }
        deliveries
    }

    pub(crate) fn reconcile_leave_vote(&mut self, deliveries: &mut Vec<Delivery>) {
        let Some(poll) = &self.leave_vote else { return };
        if self.closed {
            self.leave_vote = None;
            return;
        }
        if deliveries.iter().any(|d| {
            matches!(&d.message.event,
            ServerEvent::GameSnapshot(game) if game.settlement().is_some())
        }) || self
            .players
            .iter()
            .any(|p| p.left && poll.snapshot.votes.iter().any(|(id, _)| *id == p.id))
        {
            self.leave_vote = None;
            deliveries.extend(self.broadcast_moderation(None));
        }
    }

    pub(crate) fn advance_leave_vote(&mut self, elapsed: Duration, deliveries: &mut Vec<Delivery>) {
        self.reconcile_leave_vote(deliveries);
        let Some(poll) = &mut self.leave_vote else {
            return;
        };
        poll.remaining = poll.remaining.saturating_sub(elapsed);
        let seconds = poll.remaining.as_millis().div_ceil(1000) as u8;
        if seconds == 0 {
            self.bump_revision();
            deliveries.extend(self.fail_leave_vote("投票已超时，你仍在房间中。"));
        } else if seconds != poll.snapshot.seconds_left {
            poll.snapshot.seconds_left = seconds;
            deliveries.extend(self.broadcast_moderation(None));
        }
    }
}
