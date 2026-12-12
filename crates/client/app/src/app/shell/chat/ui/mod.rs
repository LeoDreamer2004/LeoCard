//! 聊天抽屉、菜单、消息气泡与相关动画。

mod animation;
mod bubbles;
mod controls;
mod help;
mod history;
mod menus;
mod panel;

pub(crate) use animation::*;
pub(crate) use bubbles::*;
pub(crate) use help::*;
pub(crate) use history::sync_chat_history;
pub(crate) use menus::*;
pub(crate) use panel::*;
