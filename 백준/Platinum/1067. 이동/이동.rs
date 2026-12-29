use std::f64::consts::TAU;
use std::io::{self, Read};
use std::ops::{Add, Mul, Sub};

#[derive(Clone, Copy, Default)]
struct Complex {
    re: f64,
    im: f64,
}

impl Add for Complex {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self {
            re: self.re + rhs.re,
            im: self.im + rhs.im,
        }
    }
}

impl Sub for Complex {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self {
            re: self.re - rhs.re,
            im: self.im - rhs.im,
        }
    }
}

impl Mul for Complex {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        Self {
            re: self.re * rhs.re - self.im * rhs.im,
            im: self.re * rhs.im + self.im * rhs.re,
        }
    }
}

fn fft(a: &mut [Complex], inverse: bool) {
    let m = a.len();
    debug_assert!(m.is_power_of_two());

    let bits = m.trailing_zeros();

    for i in 1..m {
        let j = i.reverse_bits() >> (usize::BITS - bits);

        if i < j {
            a.swap(i, j);
        }
    }

    let sign = if inverse { -1.0 } else { 1.0 };
    let mut len = 2;

    while len <= m {
        let half = len / 2;
        let angle = sign * TAU / len as f64;
        let (sin, cos) = angle.sin_cos();
        let omega = Complex { re: cos, im: sin };

        for block in a.chunks_exact_mut(len) {
            let mut w = Complex { re: 1.0, im: 0.0 };

            for k in 0..half {
                let u = block[k];
                let v = w * block[k + half];

                block[k] = u + v;
                block[k + half] = u - v;

                w = w * omega;
            }
        }

        len *= 2;
    }

    if inverse {
        for z in a {
            z.re /= m as f64;
            z.im /= m as f64;
        }
    }
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut it = input.split_whitespace();
    let n: usize = it.next().unwrap().parse().unwrap();
    let m = (2 * n - 1).next_power_of_two();

    let mut p = vec![Complex::default(); m];

    for z in p[..n].iter_mut().rev() {
        z.re = it.next().unwrap().parse().unwrap();
    }

    for z in &mut p[..n] {
        z.im = it.next().unwrap().parse().unwrap();
    }

    for j in 0..n - 1 {
        p[n + j].im = p[j].im;
    }

    fft(&mut p, false);

    for z in &mut p {
        *z = *z * *z;
    }

    fft(&mut p, true);

    let answer = p[n - 1..2 * n - 1]
        .iter()
        .map(|z| (z.im / 2.0).round() as i64)
        .max()
        .unwrap();

    println!("{}", answer);
}