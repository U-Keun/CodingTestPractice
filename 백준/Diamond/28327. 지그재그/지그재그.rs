use std::io::{self, Read, Write};

fn contribution(a: &[usize], l: usize, i: usize, r: usize) -> u128 {
    let n = a.len() - 2;
    let all = i as u128 * (n + 1 - i) as u128;

    if l != 0 && r != n + 1 && (a[l] < a[i]) == (a[i] < a[r]) {
        all - l as u128 * (n + 1 - r) as u128
    } else {
        all
    }
}

fn solve(a: &[usize]) -> Vec<u128> {
    let n = a.len() - 2;

    let mut pos = vec![0; n + 1];
    let mut prev = vec![0; n + 2];
    let mut next = vec![0; n + 2];
    let mut w = vec![0u128; n + 2];
    let mut ans = vec![0u128; n + 1];

    let mut s = 0;

    // S_n 계산 및 배열 초기화
    for i in 1..=n {
        pos[a[i]] = i;

        prev[i] = i - 1;
        next[i] = i + 1;

        w[i] = contribution(a, i - 1, i, i + 1);
        s += w[i];
    }

    // 가장 큰 원소부터 제거
    for k in (1..=n).rev() {
        ans[k] = s;

        let p = pos[k];
        let (x, y) = (prev[p], next[p]);

        // 기존 기여량 제거
        s -= w[x] + w[p] + w[y];
        w[p] = 0;

        // p 제거
        next[x] = y;
        prev[y] = x;

        // 양옆 원소의 기여량 갱신
        if x != 0 {
            w[x] = contribution(a, prev[x], x, y);
        }

        if y != n + 1 {
            w[y] = contribution(a, x, y, next[y]);
        }

        // 새로운 기여량 반영
        s += w[x] + w[y];
    }

    ans
}

fn main() -> io::Result<()> {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;
    let mut it = input.split_whitespace();

    let n: usize = it.next().unwrap().parse().unwrap();
    let mut a = vec![0; n + 2];

    for i in 1..=n {
        a[i] = it.next().unwrap().parse().unwrap();
    }

    let ans = solve(&a);

    let mut out = io::BufWriter::new(io::stdout().lock());

    for k in 1..=n {
        writeln!(out, "{}", ans[k])?;
    }

    out.flush()
}