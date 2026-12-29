include!("graph.rs");

pub fn turning(cast: f32, speed: f32, pct: f32) -> f32 {
    let r = pct / 100.;
    if cast >= 0. && speed > 0. && r > 0. && r.is_finite() {
        cast * speed * (1. + r) / r
    } else {
        f32::INFINITY
    }
}
pub fn sharp(output: f32, equipped: f32, price: f32) -> bool {
    leaf_sharp(&World {
        output,
        equipped,
        price,
        ..Default::default()
    })
}
pub fn sturdy(protection: f32, defense: f32) -> bool {
    leaf_sturdy(&World {
        protection,
        defense,
        ..Default::default()
    })
}
pub fn better(item: [f32; 5]) -> bool {
    let [out, old, armor, def, price] = item;
    sharp(out, old, price) || sturdy(armor, def)
}
pub fn wear(item: [f32; 5], money: f32, able: bool, fit: bool) -> bool {
    able && fit && item[4] >= 0. && item[4] <= money && better(item)
}
pub fn worth(xp: f32, journey: f32, pace: f32, bonus: f32) -> bool {
    pace > 0.
        && leaf_worth(&World {
            experience: xp + bonus * pace,
            journey,
            pace,
            ..Default::default()
        })
}
#[derive(Clone, Copy, Debug)]
pub struct Offer {
    pub level: u32,
    pub group: u32,
    pub price: u32,
    pub seconds: f32,
    pub income: u32,
}
pub fn plan(cash: u32, offers: &[Offer]) -> f32 {
    let mut states = std::collections::BTreeMap::from([(0u32, 0f32)]);
    let mut cap = cash;
    let mut i = 0;
    while i < offers.len() {
        let first = offers[i];
        cap = cap.checked_add(first.income).unwrap();
        let mut next = states.clone();
        while i < offers.len() && offers[i].group == first.group {
            let o = offers[i];
            assert_eq!((o.level, o.income), (first.level, first.income));
            for (&spent, &value) in &states {
                if o.price <= cap - spent {
                    let v = next.entry(spent + o.price).or_default();
                    *v = v.max(value + o.seconds);
                }
            }
            i += 1;
        }
        if i < offers.len() {
            assert!(offers[i].level >= first.level && offers[i].group > first.group)
        }
        let mut best = -1.;
        next.retain(|_, v| {
            if *v > best {
                best = *v;
                true
            } else {
                false
            }
        });
        states = next;
    }
    *states.last_key_value().unwrap().1
}
pub fn quest(cash: u32, coin: u32, sale: u32, gear: f32, offers: &[Offer]) -> f32 {
    let base = plan(cash, offers);
    let paid = cash.checked_add(coin).unwrap();
    let sold = plan(paid.checked_add(sale).unwrap(), offers);
    let kept = plan(paid, offers) + gear;
    sold.max(kept) - base
}
pub fn ride(distance: f32, cast: f32, speed: f32, pct: f32) -> bool {
    distance > turning(cast, speed, pct)
}
pub fn buy_now(cash: u32, candidate: Offer, future: &[Offer]) -> bool {
    candidate.price <= cash
        && candidate.seconds + plan(cash - candidate.price, future) > plan(cash, future)
}
pub fn economic_wear(
    item: [f32; 5],
    cash: u32,
    able: bool,
    fit: bool,
    candidate: Offer,
    future: &[Offer],
) -> bool {
    let [output, equipped, armor, defense, price] = item;
    able && fit
        && price == candidate.price as f32
        && (output > equipped || armor > defense)
        && buy_now(cash, candidate, future)
}
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("stdin") => {
            for (i, line) in std::io::stdin().lines().enumerate() {
                let line = line.unwrap();
                let Ok(p) = line
                    .split_whitespace()
                    .map(str::parse::<f32>)
                    .collect::<Result<Vec<_>, _>>()
                else {
                    continue;
                };
                match p.as_slice() {
                    &[x, j, r] => println!("{i} {}", worth(x, j, r, 0.)),
                    &[x, j, r, coin, sale, gear] => {
                        println!("{i} {}", worth(x, j, r, coin + sale.max(gear)))
                    }
                    _ => (),
                }
            }
        }
        Some("plan") => {
            for line in std::io::stdin().lines() {
                let line = line.unwrap();
                let mut p = line.split_whitespace();
                let mut num = || p.next().unwrap().parse::<u32>().unwrap();
                let (cash, coin, sale) = (num(), num(), num());
                let gear = p.next().unwrap().parse().unwrap();
                let mut offers = Vec::new();
                while let Some(level) = p.next() {
                    offers.push(Offer {
                        level: level.parse().unwrap(),
                        group: p.next().unwrap().parse().unwrap(),
                        price: p.next().unwrap().parse().unwrap(),
                        seconds: p.next().unwrap().parse().unwrap(),
                        income: p.next().unwrap().parse().unwrap(),
                    });
                }
                println!(
                    "{} {}",
                    plan(cash, &offers),
                    quest(cash, coin, sale, gear, &offers)
                );
            }
        }
        _ => {
            let options =
                [(20, 14.), (50, 42.), (35, 28.)].map(|(price, seconds)| Offer {
                    level: 10,
                    group: 1,
                    price,
                    seconds,
                    income: 0,
                });
            println!(
                "worth={} best={:?}",
                worth(900., 120., 6., 0.),
                [35, 55].map(|cash| plan(cash, &options))
            );
        }
    }
}
#[test]
fn boundaries() {
    assert!(!worth(720., 120., 6., 0.));
    assert!(worth(720., 120., 6., 1.));
    assert!(!worth(1., 0., 0., 1.));
    assert!(!sharp(115., 100., 1.));
    assert!(sharp(116., 100., 1.));
    assert!(sharp(101., 100., 0.));
    assert!(!sharp(100., 100., 0.));
    assert!(!sturdy(5., 5.));
    let i = [0., 0., 6., 5., 10.];
    assert!(wear(i, 10., true, true));
    assert!(!wear(i, 9., true, true));
    assert!(!wear(i, 10., false, true));
    assert!(!wear(i, 10., true, false));
    assert!((turning(3., 7., 60.) - 56.).abs() < 0.0001);
    assert!(turning(3., 7., 0.).is_infinite());
    assert!(!ride(turning(3., 7., 60.), 3., 7., 60.));
    assert!(ride(57., 3., 7., 60.));
}
#[test]
fn purchases() {
    let rank = Offer {
        level: 38,
        group: 1,
        price: 10,
        seconds: 5.,
        income: 0,
    };
    let chain = Offer {
        price: 15,
        seconds: 7.,
        ..rank
    };
    let mount = Offer {
        level: 40,
        group: 2,
        price: 1_200_000,
        seconds: 100.,
        income: 1_199_990,
    };
    let o = [rank, chain, mount];
    assert!(!buy_now(10, rank, &[mount]));
    assert!(economic_wear(
        [101., 100., 0., 0., 10.],
        20,
        true,
        true,
        rank,
        &[mount]
    ));
    assert!(!buy_now(
        10,
        Offer {
            seconds: 100.,
            ..rank
        },
        &[mount]
    ));
    assert_eq!(plan(10, &o), 100.);
    assert_eq!(plan(25, &o), 107.);
    assert_eq!(
        plan(
            0,
            &[
                rank,
                Offer {
                    income: 10,
                    ..mount
                }
            ]
        ),
        0.
    );
    assert_eq!(quest(10, 0, 10, 4., &o), 5.);
    assert_eq!(quest(10, 0, 10, 6., &o), 6.);
    assert_eq!(quest(10, 10, 5, 6., &o), 11.);
}
