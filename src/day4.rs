use crate::template::day;

// Need MD5 Hasher
fn problem1(input: &str) -> usize {
    for i in 0.. {
        let data = format!("{input}{i}").as_bytes().to_owned();
        if format!("{:?}", md5::compute(data)).starts_with("00000") {
            return i;
        }
    }
    0
}

// const fn problem1_const(input: &str) -> usize {
//     let mut i = 0;
//     loop {
//         let data = input;
//         let md5 = md5::compute(data);
//         if format!("{:?}", md5::compute(data)).starts_with("00000") {
//             return i;
//         }
//         i += 1;
//     }
// }
fn problem2(input: &str) -> usize {
    for i in 0.. {
        let data = format!("{input}{i}").as_bytes().to_owned();
        if format!("{:?}", md5::compute(data)).starts_with("000000") {
            return i;
        }
    }
    0
}

day!(
    input,
    1048970,
    0,
    problem1(input),
    problem2(input),
    "pqrstuv",
    "ckczppom"
);
