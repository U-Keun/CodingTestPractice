use std::io::{self, Read, Write};

macro_rules! next {
    ($it:expr, $t:ty) => {
        $it.next().unwrap().parse::<$t>().unwrap()
    };
}

fn main() {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap();
    let mut it = buf.split_whitespace();

    let t = next!(it, usize);

    // Precompute binomial coefficients
    let mut c = vec![[0.0_f64; 101]; 2002];

    c[0][0] = 1.0;

    for i in 1..=2001 {
        c[i][0] = 1.0;

        for j in 1..=i.min(100) {
            c[i][j] = c[i - 1][j - 1] + c[i - 1][j];
        }
    }

    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());

    for _ in 0..t {
        let n1 = next!(it, usize);
        let m1 = next!(it, usize);
        let n2 = next!(it, usize);
        let m2 = next!(it, usize);

        let n = n1 + n2 + 1;
        let mut sum = 0.0;

        for k in 0..=m2 {
            sum += c[n2 + 1][k] / c[n][m1 + k];
        }

        let ans = sum * c[n1][m1]
            * (n1 + 1) as f64 / (n + 1) as f64;

        writeln!(out, "{:.15}", ans).unwrap();
    }
}