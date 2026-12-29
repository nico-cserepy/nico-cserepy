use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    io::{self, Read},
};
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct Entry {
    hi: u32,
    lo: u32,
    v: f32,
    pad: u32,
}

fn hash(input: &[u8]) -> [u32; 8] {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0xfc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x6ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut data = input.to_vec();
    data.push(128);
    while data.len() % 64 != 56 {
        data.push(0)
    }
    data.extend((input.len() as u64 * 8).to_be_bytes());
    for block in data.chunks_exact(64) {
        let mut w = [0u32; 64];
        for (i, x) in block.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes(x.try_into().unwrap());
        }
        for i in 16..64 {
            let x = w[i - 15];
            let y = w[i - 2];
            w[i] = w[i - 16]
                .wrapping_add(x.rotate_right(7) ^ x.rotate_right(18) ^ (x >> 3))
                .wrapping_add(w[i - 7])
                .wrapping_add(y.rotate_right(17) ^ y.rotate_right(19) ^ (y >> 10));
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut z] = h;
        for i in 0..64 {
            let t = z
                .wrapping_add(e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25))
                .wrapping_add((e & f) ^ (!e & g))
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let u = (a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22))
                .wrapping_add((a & b) ^ (b & c) ^ (a & c));
            [a, b, c, d, e, f, g, z] = [t.wrapping_add(u), a, b, c, d.wrapping_add(t), e, f, g];
        }
        for (x, y) in h.iter_mut().zip([a, b, c, d, e, f, g, z]) {
            *x = x.wrapping_add(y);
        }
    }
    h
}
type R<T> = Result<T, String>;
fn pack(lists: &[Vec<(String, f32)>]) -> R<(Vec<Entry>, Vec<u32>)> {
    let mut keys = BTreeMap::new();
    let mut entries = vec![];
    let mut at = vec![0u32];
    for list in lists {
        let mut sorted = BTreeMap::new();
        for (name, x) in list {
            let [hi, lo, ..] = hash(name.as_bytes());
            if name.is_empty()
                || !x.is_finite()
                || keys.insert((hi, lo), name).is_some_and(|old| old != name)
                || sorted.insert((hi, lo), *x as f64).is_some()
            {
                return Err("bad, duplicate or colliding key".into());
            }
        }
        let norm = sorted.values().map(|v| v * v).sum::<f64>().sqrt();
        for ((hi, lo), x) in sorted {
            entries.push(Entry {
                hi,
                lo,
                v: if norm == 0. { 0. } else { (x / norm) as f32 },
                pad: 0,
            });
        }
        at.push(entries.len().try_into().map_err(|_| "too many entries")?);
    }
    Ok((entries, at))
}
fn cosine_cpu(entries: &[Entry], at: &[u32]) -> Vec<f32> {
    let n = at.len() - 1;
    let mut out = vec![0.0f32; n * n];
    for y in 0..n {
        for x in 0..n {
            let (mut i, mut j) = (at[x] as usize, at[y] as usize);
            let mut sum = 0.0f32;
            while i < at[x + 1] as usize && j < at[y + 1] as usize {
                let a = ((entries[i].hi as u64) << 32) | entries[i].lo as u64;
                let b = ((entries[j].hi as u64) << 32) | entries[j].lo as u64;
                if a == b {
                    sum = entries[i].v.mul_add(entries[j].v, sum);
                    i += 1;
                    j += 1;
                } else if a < b {
                    i += 1;
                } else {
                    j += 1;
                }
            }
            out[y * n + x] = sum;
        }
    }
    out
}

fn num(x: &str) -> R<f64> {
    x.parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .ok_or_else(|| format!("invalid number {x}"))
}
fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len() as f64
}
fn residual(rows: &[Vec<&str>]) -> R<()> {
    let mut pairs = BTreeMap::new();
    let mut deltas = vec![];
    for row in rows {
        if row.len() != rows[0].len() {
            return Err("mixed formats".into());
        }
        match row.as_slice() {
            [p, o] => deltas.push((num(o)? - num(p)?, 0.)),
            [id, arm, p, o, s] => {
                let k = match *arm {
                    "base" | "off" => 0,
                    "rung" | "on" => 1,
                    _ => return Err("unknown arm".into()),
                };
                if pairs.entry(id).or_insert([None; 2])[k]
                    .replace((num(o)? - num(p)?, num(s)?))
                    .is_some()
                {
                    return Err(format!("duplicate arm for {id}"));
                }
            }
            _ => {
                return Err(
                    "expected forecast observed or start arm forecast observed shift".into(),
                )
            }
        }
    }
    for (id, pair) in pairs {
        let [Some(a), Some(b)] = pair else {
            return Err(format!("missing arm for {id}"));
        };
        deltas.push((a.0 - b.0, a.1 - b.1))
    }
    let n = deltas.len();
    if n < 2 {
        return Err("need two independent observations".into());
    }
    let r: Vec<_> = deltas.iter().map(|(x, s)| x - s).collect();
    let m = mean(&r);
    let shift = deltas.iter().map(|x| x.1).sum::<f64>() / n as f64;
    let se = r.iter().map(|v| (v - m).powi(2)).sum::<f64>().sqrt() / (n - 1) as f64;
    if !se.is_finite() || !(m + shift).is_finite() {
        return Err("residual overflow".into());
    }
    let z = if se > 0. {
        format!("{:.6}", m / se)
    } else {
        "NA".into()
    };
    println!(
        "n={n} mean_residual={m:.9} hc3_se={se:.9} z={z} error={:.9} shift={shift:.9} flag={}",
        m + shift,
        m.abs() > 2. * se
    );
    Ok(())
}
type Matrix = Vec<Vec<f64>>;
fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}
fn fit(x: &Matrix, y: &[f64]) -> R<(f64, Vec<f64>, Vec<f64>)> {
    let p = x[0].len();
    let mut a = vec![vec![0.; 2 * p]; p];
    let mut rhs = vec![0.; p];
    for (i, row) in a.iter_mut().enumerate() {
        row[p + i] = 1.;
        for (v, t) in x.iter().zip(y) {
            rhs[i] += v[i] * t;
            for j in 0..p {
                row[j] += v[i] * v[j]
            }
        }
    }
    for i in 0..p {
        let k = (i..p)
            .max_by(|&u, &v| a[u][i].abs().total_cmp(&a[v][i].abs()))
            .unwrap();
        a.swap(i, k);
        let d = a[i][i];
        if d.abs() < 1e-12 {
            return Err("singular design".into());
        }
        for v in &mut a[i] {
            *v /= d
        }
        let pivot = a[i].clone();
        for (j, row) in a.iter_mut().enumerate() {
            if i != j {
                let f = row[i];
                for (v, b) in row.iter_mut().zip(&pivot) {
                    *v -= f * b
                }
            }
        }
    }
    let apply = |v: &[f64]| a.iter().map(|row| dot(&row[p..], v)).collect::<Vec<_>>();
    let beta = apply(&rhs);
    let mut var = vec![0.; p];
    let mut sse = 0.;
    for (row, t) in x.iter().zip(y) {
        let r = t - dot(row, &beta);
        sse += r * r;
        let w = apply(row);
        let denom = 1. - dot(row, &w);
        if denom <= 1e-12 {
            return Err("HC3 undefined at unit leverage".into());
        }
        for (z, u) in var.iter_mut().zip(w) {
            *z += (u * r / denom).powi(2)
        }
    }
    if !sse.is_finite() || var.iter().any(|v| !v.is_finite()) {
        return Err("fit overflow".into());
    }
    Ok((sse, beta, var.into_iter().map(f64::sqrt).collect()))
}
fn variance(rows: &[Vec<&str>]) -> R<()> {
    let mut ids = BTreeSet::new();
    let mut y = vec![];
    for r in rows {
        if r.len() != rows[0].len() || !matches!(r.len(), 3 | 4) {
            return Err("expected primary secondary value [id]".into());
        }
        if r.len() == 4 && !ids.insert(r[3]) {
            return Err("duplicate observation".into());
        }
        y.push(num(r[2])?)
    }
    let mu = mean(&y);
    let total = y.iter().map(|v| (v - mu).powi(2)).sum::<f64>();
    if total == 0. || !total.is_finite() {
        return Err("undefined total variance".into());
    }
    let mut x = vec![vec![1.]; rows.len()];
    let mut names = vec!["intercept".to_owned()];
    let mut single = [0.; 2];
    for j in 0..2 {
        let levels = rows.iter().map(|r| r[j]).collect::<BTreeSet<_>>();
        if levels.len() < 2 {
            return Err("need two levels per factor".into());
        }
        let mut sub = vec![vec![1.]; rows.len()];
        for (i, level) in levels.into_iter().enumerate() {
            let factor = ["primary", "secondary"][j];
            if i == 0 {
                names[0] += &format!(" {factor}={level}");
                continue;
            }
            names.push(format!("{factor}={level}"));
            for (k, r) in rows.iter().enumerate() {
                let value = f64::from(r[j] == level);
                x[k].push(value);
                sub[k].push(value)
            }
        }
        single[j] = fit(&sub, &y)?.0;
    }
    let (s, b, se) = fit(&x, &y)?;
    println!(
        "n={} df={} r2={:.9} sse={s:.9}",
        rows.len(),
        rows.len() - b.len(),
        1. - s / total
    );
    for j in 0..2 {
        let other = single[1 - j];
        let unique = (other - s).max(0.);
        let partial = if other > total * 1e-24 {
            format!("{:.9}", unique / other)
        } else {
            "NA".into()
        };
        println!(
            "{} sequential={:.9} unique={:.9} partial_r2={partial}",
            ["primary", "secondary"][j],
            if j == 0 {
                1. - single[0] / total
            } else {
                unique / total
            },
            unique / total
        )
    }
    for ((name, v), e) in names.iter().zip(b).zip(se) {
        println!("{name} estimate={v:.9} hc3_se={e:.9}")
    }
    Ok(())
}
fn run() -> R<()> {
    let arg = env::args().nth(1);
    if arg.is_none() {
        let lists = [
            ["1 Hunter Human", "prey", "heal"],
            ["2 Hunter Human", "prey", "heal"],
            ["1 Opus Low", "predicate", "heal"],
        ]
        .map(|a| {
            a.into_iter()
                .zip([1., 2., 1.])
                .map(|(k, x)| (k.into(), if k == "predicate" { 3. } else { x }))
                .collect()
        });
        let (e, at) = pack(&lists)?;
        let mat = cosine_cpu(&e, &at);
        println!(
            "vectors={} entries={} self_sim={:.6} cross_sim={:.6}",
            lists.len(),
            e.len(),
            mat[0],
            mat[1]
        );
        return Ok(());
    }
    let mut bytes = vec![];
    io::stdin()
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if arg.as_deref() == Some("seal") {
        print!("sha256:");
        for x in hash(&bytes) {
            print!("{x:08x}")
        }
        println!();
        return Ok(());
    }
    let input = std::str::from_utf8(&bytes).map_err(|_| "invalid UTF-8")?;
    let rows: Vec<Vec<_>> = input
        .lines()
        .map(|l| l.split_whitespace().collect())
        .collect();
    if rows.is_empty() || rows.iter().any(Vec::is_empty) {
        return Err("empty input or row".into());
    }
    match arg.as_deref() {
        Some("residual") => residual(&rows),
        Some("variance") => variance(&rows),
        Some("cosine") => {
            let mut lists = vec![];
            for row in rows {
                let mut list = vec![];
                if row != ["-"] {
                    for item in row {
                        let (k, v) = item.rsplit_once('=').ok_or("expected feature=value")?;
                        list.push((k.into(), num(v)? as f32))
                    }
                }
                lists.push(list)
            }
            if lists.len() > 65535 {
                return Err("matrix exceeds u32 indexing".into());
            }
            let (e, at) = pack(&lists)?;
            for row in cosine_cpu(&e, &at).chunks(lists.len()) {
                println!(
                    "{}",
                    row.iter().map(f32::to_string).collect::<Vec<_>>().join(" ")
                )
            }
            Ok(())
        }
        _ => Err("expected seal, residual, variance or cosine".into()),
    }
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digest() {
        assert_eq!(
            hash(b"abc"),
            [
                0xba7816bf, 0x8f01cfea, 0x414140de, 0x5dae2223, 0xb00361a3, 0x96177a9c, 0xb410ff61,
                0xf20015ad
            ]
        );
    }

    #[test]
    fn pairs() {
        let a = vec!["a", "on", "2", "4", "1"];
        let b = vec!["a", "off", "3", "5", "0"];
        assert!(residual(&[a.clone(), a.clone()]).is_err());
        assert!(residual(&[a.clone(), b.clone(), vec!["b", "on", "1", "1", "0"]]).is_err());
        assert!(residual(&[
            a,
            b,
            vec!["b", "off", "1", "2", "0"],
            vec!["b", "on", "3", "5", "0"]
        ])
        .is_ok());
    }

    #[test]
    fn leverage() {
        let (error, coefficients, se) = fit(&vec![vec![1.]; 3], &[1., 2., 3.]).unwrap();
        assert_eq!(error, 2.);
        assert_eq!(coefficients, [2.]);
        assert!((se[0] - 0.5f64.sqrt()).abs() < 1e-12);
        assert!(fit(
            &vec![vec![1., 0.], vec![1., 0.], vec![1., 1.]],
            &[1., 2., 3.]
        )
        .is_err());
    }

    #[test]
    fn confounding() {
        let mut rows = vec![
            vec!["A", "x", "1"],
            vec!["A", "x", "2"],
            vec!["B", "y", "3"],
            vec!["B", "y", "4"],
        ];
        assert!(variance(&rows).is_err());
        rows.extend([vec!["B", "x", "5"], vec!["A", "y", "6"]]);
        assert!(variance(&rows).is_ok());
    }

    #[test]
    fn order() {
        let x = ("x".to_string(), 4.);
        let y = ("y".to_string(), 3.);
        let (entries, at) =
            pack(&[vec![x.clone(), y.clone()], vec![y, x.clone()], vec![]]).unwrap();
        let m = cosine_cpu(&entries, &at);
        assert_eq!(m[0], m[1]);
        assert_eq!(m[2], 0.);
        assert!(pack(&[vec![x.clone(), x]]).is_err());
    }
}
