//! Commander: a Tatsugiri beside a Dondozo hides inside it (the
//! `commanding` and `commanded` volatiles), and Order Up.

use crate::battle::{Battle, MonRef};
use crate::dex::events::Event;
use crate::dex::types::*;
use crate::kinds::{AbilityKind, EffectRef};
use crate::state::ActionKind;

impl Battle {
    /// Whether `r` is a Tatsugiri inside its ally (`commanding`).
    #[inline(always)]
    pub(crate) fn commanding(&self, r: MonRef) -> bool {
        self.mon(r).vol.commanding
    }

    /// Commander's `onUpdate` (also its `onStart` and `onAnySwitchIn`): in
    /// doubles, a Tatsugiri whose ally is a Dondozo cancels its actions and
    /// goes in, and the Dondozo gets +2 in every stat; it comes back out
    /// when the ally is gone.
    pub(crate) fn commander_update(&mut self, r: MonRef) {
        if !self.has_ability(r, AbilityKind::Commander) || self.sides[r.0].n_active != 2 {
            return;
        }
        // Not between a switch-in and its SwitchIn event.
        if matches!(
            self.queue.front().map(|a| &a.kind),
            Some(ActionKind::RunSwitch { .. })
        ) {
            return;
        }
        let ally = self.allies_of(r).first().copied();
        if self.mon(r).switch_flag || ally.is_some_and(|a| self.mon(a).switch_flag) {
            return;
        }
        let base = |b: &Battle, x: MonRef| -> String {
            b.dex.species(b.mon(x).base_species).base_species.clone()
        };
        let pair = ally.filter(|&a| base(self, r) == "Tatsugiri" && base(self, a) == "Dondozo");
        let Some(ally) = pair else {
            self.mon_mut(r).vol.commanding = false;
            return;
        };
        if self.mon(r).vol.commanding {
            if self.mon(ally).fainted {
                self.mon_mut(r).vol.commanding = false;
            }
            return;
        }
        if self.mon(ally).vol.commanded.is_some() {
            return;
        }
        self.cancel_action(r);
        let (ri, ai) = (self.ident(r), self.ident(ally));
        log_line!(self, "|-activate|{ri}|ability: Commander|[of] {ai}");
        // addVolatile('commanding'), then addVolatile('commanded', pokemon):
        // each runs the Immunity and TryAddVolatile events.
        if self.mon(r).hp > 0 {
            self.event_sort(Event::Immunity, r, None, &[]);
            self.try_add_volatile_sort(r);
            self.mon_mut(r).vol.commanding = true;
        }
        if self.mon(ally).hp > 0 {
            self.event_sort(Event::Immunity, ally, None, &[]);
            self.try_add_volatile_sort(ally);
            self.mon_mut(ally).vol.commanded = Some(r);
            // The volatile's onStart: +2 Attack, Special Attack, Speed,
            // Defense and Special Defense, in that order.
            let mut mb = MoveBoosts::default();
            let order = [Boost::Atk, Boost::Spa, Boost::Spe, Boost::Def, Boost::Spd];
            for (k, b) in order.iter().enumerate() {
                mb.vals[*b as usize] = 2;
                mb.order[k] = *b as u8;
            }
            mb.order[5] = Boost::Accuracy as u8;
            mb.order[6] = Boost::Evasion as u8;
            self.boost_listed(ally, &mb, Some(r), EffectRef::Other, false, false);
        }
    }

    /// Showdown `queue.cancelAction`: the Pokémon's queued actions go, but
    /// not its `runSwitch`.
    pub(crate) fn cancel_action(&mut self, r: MonRef) {
        self.queue.retain(|a| match a.kind {
            ActionKind::Move { side, mon, .. }
            | ActionKind::MegaEvo { side, mon }
            | ActionKind::Switch { side, mon, .. }
            | ActionKind::Revive { side, mon, .. }
            | ActionKind::PriorityCharge { side, mon, .. }
            | ActionKind::BeforeTurnMove { side, mon, .. } => (side, mon) != r,
            _ => true,
        });
    }

    /// Order Up's `onAfterMoveSecondarySelf` (Champions: its Tatsugiri must
    /// still be on the field): +1 Defense for a Droopy one, Speed for a
    /// Stretchy one, else Attack.
    pub(crate) fn order_up(&mut self, r: MonRef, mv: MoveId) {
        let Some(t) = self.mon(r).vol.commanded else {
            return;
        };
        let tm = self.mon(t);
        if !tm.is_active || tm.fainted || tm.revived {
            return;
        }
        let sp = self.dex.species(tm.base_species);
        if sp.base_species != "Tatsugiri" {
            return;
        }
        let stat = match sp.name.as_str() {
            "Tatsugiri-Droopy" => Boost::Def,
            "Tatsugiri-Stretchy" => Boost::Spe,
            _ => Boost::Atk,
        };
        let mut b = [0i8; 7];
        b[stat as usize] = 1;
        self.boost(r, &b, Some(r), EffectRef::Move(mv), false, false);
    }
}
