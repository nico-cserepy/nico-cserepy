include!("graph.rs");

const UNITS: usize = 4;
const KEYS: usize = 8;
const TENTHS_PER_SECOND: i32 = 10;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct Key {
    claim: u32,
    cost: f32,
    impact: f32,
    scald: f32,
    duration: f32,
    casting: f32,
    cooldown: i32,
    range: f32,
    heals: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct UnitSpec {
    side: u32,
    pet: u32,
    level: f32,
    full: f32,
    capacity: f32,
    armor: f32,
    blow: f32,
    swing: i32,
    food: f32,
    water: f32,
    key_count: u32,
    keys: [Key; KEYS],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct Stage {
    unit_count: u32,
    limit: i32,
    units: [UnitSpec; UNITS],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct State {
    seed: u32,
    clock: i32,
    winner: u32,
    health: [f32; UNITS],
    power: [f32; UNITS],
    distance: [f32; UNITS],
    swing_at: [i32; UNITS],
    gcd_at: [i32; UNITS],
    cast_end: [i32; UNITS],
    cast_key: [u32; UNITS],
    burn_end: [i32; UNITS],
    burn_rate: [f32; UNITS],
    ready_at: [[i32; KEYS]; UNITS],
}

fn roll(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    ((*seed >> 8) as f32) / 16777216.0
}

fn mitigation(armor: f32, attacker_level: f32) -> f32 {
    let half = 400.0 + 85.0 * attacker_level;
    let share = armor / (armor + half);
    if share > 0.75 {
        0.75
    } else if share < 0.0 {
        0.0
    } else {
        share
    }
}

fn alive_side(stage: &Stage, state: &State, side: u32) -> bool {
    let mut i = 0usize;
    while i < stage.unit_count as usize {
        if stage.units[i].side == side && stage.units[i].pet == 0 && state.health[i] > 0.0 {
            return true;
        }
        i += 1;
    }
    false
}

fn foe_of(stage: &Stage, state: &State, me: usize) -> Option<usize> {
    let side = stage.units[me].side;
    let mut i = 0usize;
    while i < stage.unit_count as usize {
        if stage.units[i].side != side && state.health[i] > 0.0 {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn open(stage: &Stage, seed: u32) -> State {
    let mut state = State::default();
    state.seed = if seed == 0 { 1 } else { seed };
    let mut i = 0usize;
    while i < stage.unit_count as usize {
        state.health[i] = stage.units[i].full;
        state.power[i] = stage.units[i].capacity;
        state.distance[i] = 20.0;
        i += 1;
    }
    state
}

fn tenth(stage: &Stage, state: &mut State) {
    if state.winner != 0 || state.clock >= stage.limit {
        return;
    }
    state.clock += 1;
    let mut i = 0usize;
    while i < stage.unit_count as usize {
        if state.health[i] <= 0.0 {
            i += 1;
            continue;
        }
        if state.burn_end[i] >= state.clock && state.clock % TENTHS_PER_SECOND == 0 {
            state.health[i] = (state.health[i] - state.burn_rate[i]).max(0.0);
        }
        if state.health[i] <= 0.0 {
            i += 1;
            continue;
        }
        let Some(foe) = foe_of(stage, state, i) else {
            i += 1;
            continue;
        };
        let spec = stage.units[i];
        let enemy = stage.units[foe];
        if state.cast_end[i] > 0 && state.clock >= state.cast_end[i] {
            let k = spec.keys[state.cast_key[i] as usize];
            state.cast_end[i] = 0;
            if k.heals == 1 {
                state.health[i] = (state.health[i] + k.impact).min(spec.full);
            } else {
                let crit = if roll(&mut state.seed) < 0.05 {
                    1.5
                } else {
                    1.0
                };
                let dmg = k.impact * crit;
                state.health[foe] = (state.health[foe] - dmg).max(0.0);
                if k.duration > 0.0 && k.scald > 0.0 {
                    state.burn_end[foe] = state.clock + (k.duration * 10.0) as i32;
                    state.burn_rate[foe] = k.scald;
                }
            }
        }
        if state.health[foe] <= 0.0 {
            i += 1;
            continue;
        }
        if state.cast_end[i] == 0 {
            let mut chosen: Option<usize> = None;
            let mut kidx = 0usize;
            while kidx < spec.key_count as usize {
                let k = spec.keys[kidx];
                let ready =
                    state.clock >= state.gcd_at[i] && state.clock >= state.ready_at[i][kidx];
                let in_range = k.heals == 1 || state.distance[i] <= k.range;
                let affordable = state.power[i] >= k.cost;
                if ready && in_range && affordable {
                    let mut w = World::default();
                    w.lit = 1.0;
                    w.wait = 0.0;
                    w.current = 0.0;
                    w.range = 1.0;
                    w.health = state.health[i];
                    w.full = spec.full;
                    w.reserve = state.power[i];
                    w.capacity = spec.capacity;
                    w.level = spec.level;
                    w.danger = enemy.level;
                    w.life = state.health[foe];
                    w.foes = 1.0;
                    w.close = if state.distance[i] <= 5.0 { 1.0 } else { 0.0 };
                    w.lasting = if state.burn_end[foe] > state.clock {
                        (state.burn_end[foe] - state.clock) as f32 / 10.0
                    } else {
                        0.0
                    };
                    w.blows = if spec.swing > 0 {
                        spec.blow / (spec.swing as f32 / 10.0)
                    } else {
                        1.0
                    };
                    w.food = spec.food.max(1.0);
                    w.water = spec.water;
                    w.cost = k.cost;
                    w.impact = k.impact;
                    w.scald = k.scald;
                    w.duration = k.duration;
                    w.casting = k.casting;
                    if claims_holds(k.claim, &w) {
                        chosen = Some(kidx);
                        break;
                    }
                }
                kidx += 1;
            }
            if let Some(kidx) = chosen {
                let k = spec.keys[kidx];
                state.power[i] -= k.cost;
                state.gcd_at[i] = state.clock + 15;
                state.ready_at[i][kidx] = state.clock + k.cooldown;
                if k.casting > 0.0 {
                    state.cast_end[i] = state.clock + (k.casting * 10.0) as i32;
                    state.cast_key[i] = kidx as u32;
                } else if k.heals == 1 {
                    state.health[i] = (state.health[i] + k.impact).min(spec.full);
                } else {
                    let crit = if roll(&mut state.seed) < 0.05 {
                        1.5
                    } else {
                        1.0
                    };
                    let dmg = k.impact * crit;
                    state.health[foe] = (state.health[foe] - dmg).max(0.0);
                    if k.duration > 0.0 && k.scald > 0.0 {
                        state.burn_end[foe] = state.clock + (k.duration * 10.0) as i32;
                        state.burn_rate[foe] = k.scald;
                    }
                }
            }
        }
        if state.distance[i] > 5.0 && state.cast_end[i] == 0 {
            state.distance[i] = (state.distance[i] - 0.7).max(0.0);
        }
        if state.health[foe] > 0.0
            && state.distance[i] <= 5.0
            && state.cast_end[i] == 0
            && spec.swing > 0
            && state.clock >= state.swing_at[i]
        {
            state.swing_at[i] = state.clock + spec.swing;
            let miss = roll(&mut state.seed) < 0.05;
            if !miss {
                let crit = if roll(&mut state.seed) < 0.05 {
                    2.0
                } else {
                    1.0
                };
                let dmg = spec.blow * crit * (1.0 - mitigation(enemy.armor, spec.level));
                state.health[foe] = (state.health[foe] - dmg).max(0.0);
            }
        }
        i += 1;
    }
    let s0 = alive_side(stage, state, 0);
    let s1 = alive_side(stage, state, 1);
    if !s0 && !s1 {
        state.winner = 3;
    } else if !s1 {
        state.winner = 1;
    } else if !s0 {
        state.winner = 2;
    }
}

fn simulate(stage: &Stage, seed: u32) -> State {
    let mut state = open(stage, seed);
    while state.winner == 0 && state.clock < stage.limit {
        tenth(stage, &mut state);
    }
    state
}

fn duel() -> Stage {
    let claim = |name| {
        CLAIMS
            .iter()
            .position(|&c| c == name)
            .expect("missing predicate") as u32
    };
    let mut stage = Stage {
        unit_count: 2,
        limit: 300,
        ..Stage::default()
    };
    for side in 0..2 {
        let mut fighter = UnitSpec {
            side,
            level: 1.0,
            full: 100.0,
            capacity: 30.0,
            blow: 10.0,
            swing: 10,
            food: 1.0,
            water: 1.0,
            key_count: 2,
            ..UnitSpec::default()
        };
        fighter.keys[0] = Key {
            claim: claim("heal"),
            cost: 45.0,
            impact: 20.0,
            heals: 1,
            ..Key::default()
        };
        fighter.keys[1] = Key {
            claim: claim("able"),
            cost: 30.0,
            impact: 10.0,
            range: 25.0,
            duration: 2.0,
            scald: 2.0,
            ..Key::default()
        };
        stage.units[side as usize] = fighter;
    }
    stage
}

fn main() {
    let stage = duel();
    let trials = 64;
    let mut wins = [0; 4];
    let mut ticks = 0;
    for seed in 1..=trials {
        let end = simulate(&stage, seed);
        wins[end.winner as usize] += 1;
        ticks += end.clock;
    }
    println!(
        "first={} second={} draws={} timeouts={} mean_seconds={:.2}",
        wins[1],
        wins[2],
        wins[3],
        wins[0],
        ticks as f64 / (trials as f64 * TENTHS_PER_SECOND as f64)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skip_expensive_heal_without_spending_twice() {
        let mut stage = duel();
        stage.units[1].key_count = 0;
        for (power, left, healed) in [(30.0, 0.0, false), (45.0, 0.0, true), (75.0, 30.0, true)] {
            let mut state = open(&stage, 1);
            state.health[0] = 40.0;
            state.power[0] = power;
            tenth(&stage, &mut state);
            assert_eq!(state.power[0], left);
            assert_eq!(state.health[0] == 60.0, healed);
            assert_eq!(state.health[1] < 100.0, !healed);
        }
    }

    #[test]
    fn wait_for_range_and_cooldown() {
        let stage = duel();
        let mut state = open(&stage, 1);
        state.distance[0] = 26.0;
        state.ready_at[0][1] = 4;
        for _ in 0..3 {
            tenth(&stage, &mut state);
            assert_eq!(state.power[0], 30.0);
        }
        tenth(&stage, &mut state);
        assert_eq!(state.power[0], 0.0);
    }

    #[test]
    fn a_pet_cannot_keep_its_side_in_the_fight() {
        let mut stage = duel();
        stage.unit_count = 3;
        stage.units[2] = UnitSpec {
            side: 1,
            pet: 1,
            full: 100.0,
            ..UnitSpec::default()
        };
        stage.units[1].full = 1.0;
        let state = simulate(&stage, 1);
        assert_eq!((state.winner, state.clock), (1, 1));
        assert_eq!(state.health[2], 100.0);
    }

    #[test]
    fn stop_at_the_time_limit() {
        let mut stage = duel();
        stage.limit = 1;
        let state = simulate(&stage, 1);
        assert_eq!((state.winner, state.clock), (0, 1));
    }
}
