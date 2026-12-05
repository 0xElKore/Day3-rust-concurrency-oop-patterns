fn main() {
    let array: [i32; 6] = [0, 3, 7, 42, 100, 101];

    for n in array {
        let rslt = match n {
            0 => "zero",
            1 | 3 | 5 | 7 | 9 => "odd digit",
            n @ 1..10 => "even digit",
            n @ 10..=99 if n % 2 == 0 => "even two digits",
            n @ 10..=99 => "odd two digits",
            n @ 100.. if n % 2 == 0 => "big & even",
            _ => "big",
        };
        println!("{} ->{}", n, rslt);
    }
}
