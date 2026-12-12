use std::collections::BTreeSet;

fn percentile(mut v: Vec<f64>, p: usize) -> f64 {
    v.sort_by(f64::total_cmp);
    if p == 50 && v.len().is_multiple_of(2) {
        (v[v.len() / 2 - 1] + v[v.len() / 2]) * 0.5
    } else {
        v[(v.len() * p).div_ceil(100) - 1]
    }
}

fn main() {
    let data = std::fs::read_to_string("cost.tsv").unwrap();
    let rows: Vec<_> = data
        .lines()
        .skip(1)
        .map(|row| row.split('\t').collect::<Vec<_>>())
        .collect();
    assert_eq!(rows.len(), 378);
    let mut digests = BTreeSet::new();
    let mut triples = vec![];
    for (i, three) in rows.chunks_exact(3).enumerate() {
        let mut triple = [[0.; 9]; 3];
        let seq = (i / 42 + 1) * 1000 + i % 42 + 12;
        assert!(digests.insert(three[0][12]));
        for (j, r) in three.iter().enumerate() {
            assert_eq!(r.len(), 13);
            assert_eq!(r[0].parse::<usize>().unwrap(), i / 42 + 1);
            assert_eq!(r[1].parse::<usize>().unwrap(), seq);
            assert_eq!(r[2].parse::<usize>().unwrap(), 128 + seq * 31 % 257);
            let path = r[3].as_bytes()[0];
            assert_eq!(path, b"ABCCBABCAACBCABBAC"[i % 6 * 3 + j]);
            assert_eq!(r[12], three[0][12]);
            let t = &mut triple[(path - b'A') as usize];
            for (x, cell) in t.iter_mut().zip(&r[4..12]) {
                *x = cell.parse::<u64>().unwrap() as f64;
            }
            assert_eq!(t[6], t[..6].iter().sum::<f64>());
            assert!(t[0] > 0. && t[5] > 0.);
            assert_eq!(t[7] > 0., path != b'A');
            assert_eq!(t[4] > 0., path != b'B');
            assert_eq!(t[2] > 0., path != b'A');
            t[8] = t[1] + t[2] + t[3];
        }
        triples.push(triple);
    }
    for range in [0..126, 0..42, 42..84, 84..126] {
        println!("{range:?}");
        let pool = &triples[range];
        for k in 0..3 {
            let col = |j: usize| pool.iter().map(|t| t[k][j]).collect::<Vec<f64>>();
            println!(
                "{k}: medians {:?} total p95 p99 max {:?} fuel min/max {:?}",
                (0..9).map(|j| percentile(col(j), 50)).collect::<Vec<_>>(),
                [95, 99, 100].map(|p| percentile(col(6), p)),
                [1, 100].map(|p| percentile(col(7), p))
            );
            if k == 0 {
                continue;
            }
            let ratios: Vec<_> = pool.iter().map(|t| t[k][6] / t[0][6]).collect();
            let delta: Vec<_> = pool.iter().map(|t| t[k][6] - t[0][6]).collect();
            println!(
                "paired ratios p05,p50,p95 {:?}, delta p05,p50,p95 {:?}, dispatch vs kernel {}",
                [5, 50, 95].map(|p| percentile(ratios.clone(), p)),
                [5, 50, 95].map(|p| percentile(delta.clone(), p)),
                percentile(pool.iter().map(|t| t[k][2] / t[0][4]).collect(), 50)
            );
        }
    }
}
