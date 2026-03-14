use chrono::{TimeZone, Utc};
use std::f64::consts::PI;

fn main() {
    let pime = Utc
        .with_ymd_and_hms(3, 1, 4, 15, 9, 26)
        .unwrap()
        .timestamp() as f64
        + (PI * 10000000.0).fract();

    let d = Utc::now();
    let now = d.timestamp() as f64 + (d.timestamp_subsec_nanos() as f64 / 1000000000.0);

    let mut dt = now - pime;
    for i in 0.. {
        if dt < PI.powi(i) {
            let mut z = i;
            let mut n = String::new();
            while z > -10 {
                n = format!(
                    "{n}{}{}",
                    if z == 0 { "." } else { "" },
                    (dt / PI.powi(z - 1)) as usize
                );
                dt %= PI.powi(z - 1);
                z -= 1;
            }
            println!("{}", n);
            break;
        }
    }
}
