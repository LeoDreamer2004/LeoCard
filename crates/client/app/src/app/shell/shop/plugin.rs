use super::ShopCategory;
use super::actions::dispatch_shop_actions;
#[cfg(feature = "developer")]
use super::developer::DeveloperCoinsPlugin;
use super::page::ShopList;
use super::props::{PropRemaining, remaining_label};
use super::skin::ShopCategories;
use crate::app::runtime::{ClientResource, ClientUpdateSet, UiAssets};
use crate::app::shell::{UiActionSet, UiState, scroll_modal_content};
use bevy::prelude::*;
use leocard_client::{PlayerEconomy, ShopWinSkin};
use leocard_protocol::{GameSnapshot, MahjongWinSkinId};

pub(crate) struct ShopPlugin;

impl Plugin for ShopPlugin {
    fn build(&self, app: &mut App) {
        #[cfg(feature = "developer")]
        app.add_plugins(DeveloperCoinsPlugin);
        app.add_systems(
            Update,
            (
                dispatch_shop_actions.in_set(UiActionSet),
                prepare_win_skins
                    .after(UiActionSet)
                    .after(ClientUpdateSet::Network)
                    .before(ClientUpdateSet::Compose),
                update_remaining,
                scroll_modal_content::<ShopList>,
                scroll_modal_content::<ShopCategories>,
            ),
        );
    }
}

fn update_remaining(
    economy: Res<PlayerEconomy>,
    mut ui: ResMut<UiState>,
    mut labels: Query<(&mut PropRemaining, &mut Text)>,
) {
    for (mut marker, mut text) in &mut labels {
        let active = economy.active(marker.prop);
        if active != marker.active {
            marker.active = active;
            ui.dirty = true;
        }
        let label = remaining_label(&economy, marker.prop);
        if text.0 != label {
            text.0 = label;
        }
    }
}

fn prepare_win_skins(
    ui: Res<UiState>,
    client: Option<Res<ClientResource>>,
    server: Res<AssetServer>,
    mut assets: ResMut<UiAssets>,
    mut required: Local<Vec<MahjongWinSkinId>>,
) {
    if !ui.dirty {
        return;
    }
    required.clear();
    if ui.shop.open && ui.shop.category == ShopCategory::WinSkins {
        required.extend(ShopWinSkin::ALL.map(|skin| skin.id));
    } else if let Some(GameSnapshot::Mahjong(game)) = client
        .as_ref()
        .and_then(|client| client.0.model().game_snapshot())
    {
        required.extend(
            game.players
                .iter()
                .map(|p| p.player.public_profile.economy.cosmetics.mahjong_win_skin),
        );
    }
    if !assets.mahjong_win_skins.matches(&required) {
        assets.mahjong_win_skins.prepare(&server, &required);
    }
}
