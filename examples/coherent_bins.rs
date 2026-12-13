//! Rectangular-window projection, with no device or converter model.
use std::f64::consts::PI;

fn amplitudes(samples: &[f64]) -> Result<Vec<f64>, &'static str> {
    let n = samples.len();
    if n < 3 || n % 2 == 0 {
        return Err("use an odd record length >= 3; no Nyquist bin");
    }
    Ok((0..=n/2).map(|k| {
        let (x,y) = samples.iter().enumerate().fold((0.0,0.0), |(x,y),(t,v)| {
            let p = 2.0 * PI * k as f64 * t as f64 / n as f64;
            (x + v*p.cos(), y + v*p.sin())
        });
        x.hypot(y) * (if k == 0 { 1.0 } else { 2.0 }) / n as f64
    }).collect())
}

fn wave(n: usize, k: f64) -> Vec<f64> {
    (0..n).map(|t| {
        let p = 2.0 * PI * k * t as f64 / n as f64;
        0.25 + 0.8 * (p+0.21).cos() + 0.04 * (2.0*p).sin()
    }).collect()
}

fn check() -> usize {
    let mut count = 0;
    for n in (9..70).step_by(2) {
        for k in 1..=(n-1)/4 {
            let samples = wave(n,k as f64);
            let bins = amplitudes(&samples).unwrap();
            for (j,&a) in bins.iter().enumerate() {
                let target = if j==0 {0.25} else if j==k {0.8} else if j==2*k {0.04} else {0.0};
                assert!((a-target).abs() < 1e-12);
                count += 1;
            }
            let time = samples.iter().map(|x| x*x).sum::<f64>() / n as f64;
            let frequency = bins[0].powi(2) + bins[1..].iter().map(|a| a*a/2.0).sum::<f64>();
            assert!((time-frequency).abs() < 1e-12);
        }
    }
    count
}

fn residual(bins: &[f64], keep: &[usize]) -> f64 {
    bins.iter().enumerate().skip(1).filter(|(k,_)| !keep.contains(k))
        .map(|(_,a)| a*a/2.0).sum::<f64>().sqrt()
}

fn main() {
    println!("analytic bin checks: {}", check());
    println!("coherent residual RMS: {:.6}", residual(&amplitudes(&wave(33,3.0)).unwrap(), &[3,6]));
    println!("detuned residual RMS: {:.6}", residual(&amplitudes(&wave(33,3.25)).unwrap(), &[3,6]));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_coherent_cases_and_bad_size() {
        assert!(check() > 1000);
        assert!(amplitudes(&[0.0; 8]).is_err());
        assert!(amplitudes(&[]).is_err());
    }
}
