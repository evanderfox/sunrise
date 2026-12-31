//! `AvatarRenderer` draws a mannequin with the layers it gives another player: worn armour,
//! wings, and the arrows and stingers stuck in the body.
use crate::game::client_side::native_client_session::tests::logged_client;
use crate::game::client_side::native_entity_refs::tests::with_client_game;
use crate::game::client_side::remote_client::tick::previous_tests::add_entity;
use crate::game::{ClientGame, ClientTurn};
use sunrise_items::equipment::{ARMOR, CHEST};
use sunrise_items::items::ItemStack;
use sunrise_level::chunk::Chunk;
use sunrise_protocol::entity_data::{Value, serializer};
use sunrise_protocol::packets::play::{self, Clientbound as C};

const ID: i32 = 94;

fn set_data(game: &mut ClientGame<'_>, lp: &mut ClientTurn, values: Vec<(u8, i32, Value)>) {
    let data = play::SetEntityData { id: ID, values };
    game.handle_packet(lp, C::SetEntityData(data)).unwrap();
}

/// The corners a `kind` draws bare, in iron armour, invisible in it, in an elytra after five
/// ticks, and with arrows and stingers stuck in it.
fn drawn(game: &mut ClientGame<'_>, lp: &mut ClientTurn, kind: &str) -> [Vec<[u32; 3]>; 5] {
    let key = add_entity(game, lp, ID, kind);
    let draw = |game: &mut ClientGame<'_>, lp: &mut ClientTurn| {
        game.prepare_entity_culling(lp);
        let mut out = Vec::new();
        game.mob_geometry(lp, glam::DVec3::new(2.5, 65.0, 8.5), 1.0, &mut out);
        out.iter().map(|v| v.pos.map(f32::to_bits)).collect()
    };
    let bare = draw(game, lp);
    let iron = ["boots", "leggings", "chestplate", "helmet"];
    for piece in iron {
        let stack = ItemStack::new(&format!("minecraft:iron_{piece}"), 1);
        let slot = match piece {
            "boots" => sunrise_items::equipment::FEET,
            "leggings" => sunrise_items::equipment::LEGS,
            "chestplate" => CHEST,
            _ => sunrise_items::equipment::HEAD,
        };
        let m = lp.common.lv.bodies.mobs.get_mut(key).unwrap();
        m.set_equipment_stack(slot, Some(stack));
    }
    let armored = draw(game, lp);
    set_data(game, lp, vec![(0, serializer::BYTE, Value::Byte(0x20))]);
    let invisible = draw(game, lp);
    set_data(game, lp, vec![(0, serializer::BYTE, Value::Byte(0))]);
    let m = lp.common.lv.bodies.mobs.get_mut(key).unwrap();
    for slot in ARMOR {
        m.set_equipment_stack(slot, None);
    }
    m.set_equipment_stack(CHEST, Some(ItemStack::new("minecraft:elytra", 1)));
    for _ in 0..5 {
        game.tick_remote_entities(lp, true);
    }
    let winged = draw(game, lp);
    let m = lp.common.lv.bodies.mobs.get_mut(key).unwrap();
    m.set_equipment_stack(CHEST, None);
    // LivingEntity.DATA_ARROW_COUNT_ID and DATA_STINGER_COUNT_ID.
    let stuck = [12, 13].map(|slot| (slot, serializer::INT, Value::Int(3)));
    set_data(game, lp, stuck.into());
    let stuck = draw(game, lp);
    let gone = play::RemoveEntities { ids: vec![ID] };
    game.handle_packet(lp, C::RemoveEntities(gone)).unwrap();
    [bare, armored, invisible, winged, stuck]
}

#[test]
#[ignore = "daily"]
fn a_mannequin_draws_the_layers_a_player_does() {
    mod_platform::testing::with_mods(Default::default(), || {
        with_client_game(|game| {
            game.with_here(|game, lp| {
                let _server = logged_client(game, lp);
                let chunk = Chunk::empty(0, 0);
                let world = &mut lp.common.lv.world;
                game.client.streaming.insert_remote(world, chunk);
                let player = drawn(game, lp, "minecraft:player");
                let mannequin = drawn(game, lp, "minecraft:mannequin");
                let [bare, armored, invisible, winged, stuck] = player.each_ref().map(Vec::len);
                assert_eq!(
                    armored,
                    bare + invisible,
                    "invisible, only the armour draws"
                );
                assert!(invisible > 0 && winged > bare && stuck > bare);
                for (i, what) in ["bare", "armored", "invisible", "winged", "stuck"]
                    .iter()
                    .enumerate()
                {
                    assert_eq!(mannequin[i].len(), player[i].len(), "{what}");
                    assert!(mannequin[i] == player[i], "{what}: same corners");
                }
            })
        });
    });
}
