//! Reconstructing ability effects from each player's log and request.

mod common;

use std::sync::Arc;

use ninjask::battle::log::Viewer;
use ninjask::dex::types::Stat;
use ninjask::state::SlotChoice;
use ninjask::tracker::Tracker;
use ninjask::world::{Assumptions, World};
use ninjask::{Battle, Dex};

fn battle(team: usize) -> Option<Battle> {
    let json = common::format_export("gen9championsvgc2026regmd")?;
    let dex = Arc::new(Dex::from_json(&json).unwrap());
    let team = include_str!("fixtures/regmd_teams.txt")
        .lines()
        .nth(team)
        .unwrap();
    Some(Battle::new(dex, [team; 2], ["a", "b"], 1).unwrap())
}

fn view(b: &Battle, side: usize) -> Tracker {
    let mut t = Tracker::new(b.dex.clone(), side);
    for line in b.log_lines(Viewer::Side(side), 0) {
        t.feed(&line);
    }
    t.feed_request(&b.request_json(side).unwrap());
    t
}

#[test]
fn commander_keeps_the_pair_linked_until_dondozo_faints() {
    let Some(mut b) = battle(4) else { return };
    b.choose_team(0, vec![1, 0, 2, 3]);
    b.choose_team(1, vec![3, 2, 0, 1]);
    for side in 0..2 {
        let mut t = view(&b, side);
        let w = World::from_view(&t, &Assumptions::default()).unwrap();
        assert_eq!(w.slot_options(0, 1), [SlotChoice::Pass]);
        assert_eq!(w.mon((0, 0)).vol.commanded, Some((0, 1)));
        assert_eq!(w.mon((0, 0)).boosts, b.mon((0, 0)).boosts);
        for slot in 0..2 {
            let k = t.sides[0]
                .mons
                .iter()
                .position(|m| m.slot == Some(slot))
                .unwrap();
            assert_eq!(t.trap_state(0, k), (true, false));
            assert_eq!(w.mon((0, slot)).trapped, b.mon((0, slot)).trapped);
        }
        t.feed("|faint|p1a: Dondozo");
        let w = World::from_view(&t, &Assumptions::default()).unwrap();
        assert!(!w.mon((0, 1)).vol.commanding);
    }
}

#[test]
fn commander_survives_dropping_unselected_preview_entries() {
    let Some(json) = common::format_export("gen9championsvgc2026regmd") else {
        return;
    };
    let dex = Arc::new(Dex::from_json(&json).unwrap());
    // Start the pair behind two Pokémon that won't be brought.
    let mut sets: Vec<_> = include_str!("fixtures/regmd_teams.txt")
        .lines()
        .nth(4)
        .unwrap()
        .split(']')
        .collect();
    sets.rotate_left(2);
    let team = sets.join("]");
    let mut b = Battle::new(dex, [team.as_str(); 2], ["a", "b"], 1).unwrap();
    let mut t = view(&b, 0);
    let offset = b.log.len();
    b.choose_team(0, vec![4, 5, 0, 1]);
    b.choose_team(1, vec![3, 2, 0, 1]);
    for line in b.log_lines(Viewer::Side(0), offset) {
        t.feed(&line);
    }
    t.feed_request(&b.request_json(0).unwrap());
    t.feed("|turn|2");
    let w = World::from_view(&t, &Assumptions::default()).unwrap();
    assert_eq!(w.slot_options(0, 0), [SlotChoice::Pass]);
    assert_eq!(w.mon((0, 1)).vol.commanded, Some((0, 0)));
}

#[test]
fn slow_start_counts_five_full_turns_and_restarts_on_switch_in() {
    let Some(mut b) = battle(5) else { return };
    for side in 0..2 {
        b.choose_team(side, vec![2, 0, 3, 4]);
    }
    for turn in 1..=8 {
        let expected = b.mon((0, 0)).ability_state.counter;
        for side in 0..2 {
            let w = World::from_view(&view(&b, side), &Assumptions::default()).unwrap();
            assert_eq!(w.mon((0, 0)).ability_state.counter, expected, "turn {turn}");
            if side == 0 {
                assert_eq!(
                    w.get_stat((0, 0), Stat::Spe, true, true),
                    b.get_stat((0, 0), Stat::Spe, true, true)
                );
            }
        }
        if turn == 8 {
            assert_eq!(expected, Some(5));
            break;
        }
        // Protect until Slow Start ends, then switch out and back in.
        let choice = if turn < 6 {
            "move 3, move 4"
        } else {
            "switch 3, move 4"
        };
        for side in 0..2 {
            b.choose(side, choice).unwrap();
        }
    }
}
