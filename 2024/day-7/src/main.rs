use std::{fmt::Display, fs::File, io::Read};
struct Calibration {
    res: u64,
    numbers: Vec<u64>,
}
impl Display for Calibration {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: ", self.res)?;
        for num in self.numbers.clone() {
            write!(f, " {}", num)?;
        }
        Ok(())
    }
}
fn solve(cal: &Calibration) -> bool {
    let n = (cal.numbers.len() - 1)
        .try_into()
        .expect("Couldnt convert N into u32");
    for i in 0..(2_u32.pow(n)) {
        let mut sum = 0;
        for (j, num) in cal.numbers.iter().enumerate() {
            if j == 0 {
                sum = *num;
                continue;
            }
            if (1 << (j - 1)) & i == 0 {
                sum += *num;
            } else {
                sum *= *num;
            }
        }
        if sum == cal.res {
            return true;
        }
    }
    false
}
fn main() {
    let mut buf = String::new();
    let mut f = File::open("./input").unwrap();
    f.read_to_string(&mut buf).unwrap();
    let cals = buf.lines().map(|line| {
        let tokens: Vec<&str> = line.split(':').collect();
        let res = tokens.first().unwrap().parse().unwrap();
        let numbers = tokens
            .get(1)
            .unwrap()
            .split_whitespace()
            .map(|x| x.parse().unwrap())
            .collect();
        Calibration { res, numbers }
    });

    let mut sum = 0;
    for cal in cals {
        // println!("{cal}");
        let res = solve(&cal);
        if res {
            sum += cal.res;
        }
    }
    println!("{sum}");
    // for cal in cals {
    //     println!("{cal}",);
    // }
}
