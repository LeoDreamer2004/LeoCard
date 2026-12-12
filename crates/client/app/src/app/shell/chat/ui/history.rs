use super::super::ChatPanelState;
use crate::app::presentation::{TEXT, add_text};
use crate::app::runtime::UiAssets;
use bevy::prelude::*;
use bevy::text::LineBreak;
use leocard_protocol::ChatEmoji;
use leocard_ui::{UiComposer, sliced_image, spawn_node};

const VISIBLE_MESSAGES: usize = 10;
const FONT_SIZE: f32 = 12.5;

#[derive(Component)]
#[require(Text)]
pub(crate) struct ChatHistoryRow {
    index: usize,
    emoji: Option<ChatEmoji>,
}

pub(super) fn add_chat_history(commands: &mut UiComposer, panel: Entity, assets: &UiAssets) {
    add_text(commands, panel, "聊天", 17.0, TEXT, assets);
    let history = spawn_node(
        commands,
        panel,
        Node {
            width: percent(100),
            height: px(0),
            min_height: px(0),
            flex_grow: 1.0,
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::FlexEnd,
            padding: UiRect::all(px(10)),
            overflow: Overflow::clip(),
            ..default()
        },
        None,
    );
    commands
        .entity(history)
        .insert(sliced_image(assets.home.input.clone(), 32.0, 0.45));
    let font = TextFont {
        font: assets.chat_font(),
        ..TextFont::from_font_size(FONT_SIZE)
    };
    for index in 0..VISIBLE_MESSAGES {
        let row = commands.child(
            history,
            (
                font.clone(),
                TextColor(TEXT),
                TextLayout::new(Justify::Left, LineBreak::WordOrCharacter),
                Node {
                    width: percent(100),
                    flex_shrink: 0.0,
                    ..default()
                },
            ),
        );
        commands
            .entity(row)
            .entry::<ChatHistoryRow>()
            .or_insert(ChatHistoryRow { index, emoji: None });
    }
    // Keep short histories at the top. Wrapped lines push the oldest messages out first.
    commands.child(
        history,
        Node {
            flex_grow: 1.0,
            ..default()
        },
    );
}

pub(crate) fn sync_chat_history(
    mut commands: Commands,
    chat: Res<ChatPanelState>,
    assets: Res<UiAssets>,
    mut rows: Query<(Entity, &mut ChatHistoryRow, &mut Text, &mut Node)>,
) {
    let start = chat.history.len().saturating_sub(VISIBLE_MESSAGES);
    for (entity, mut row, mut text, mut node) in &mut rows {
        if !chat.is_changed() && !row.is_added() {
            continue;
        }
        let entry = chat.history.get(start + row.index);
        let label = entry.map_or("", |entry| entry.text.as_str());
        if text.0 != label {
            text.0 = label.to_owned();
        }
        let display = if entry.is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
        let emoji = entry.and_then(|entry| entry.emoji);
        if row.emoji != emoji {
            row.emoji = emoji;
            commands.entity(entity).despawn_children();
            if let Some(emoji) = emoji {
                commands.spawn((
                    ChildOf(entity),
                    InlineImage {
                        image: assets.chat_emoji(emoji),
                        height: Some(FONT_SIZE),
                        ..default()
                    },
                ));
            }
        }
    }
}
