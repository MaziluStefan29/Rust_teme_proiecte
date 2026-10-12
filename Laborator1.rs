fn prime(num: i32) -> bool {
    if num < 2 {
        return false;
    }
    if num == 2 {
        return true;
    }
    if num % 2 == 0 {
        return false;
    }
    for d in 3..(num / 2) {
        if num % d == 0 {
            return false;
        }
    }
    true
}

fn common_divisor(num1: i32, num2: i32) -> i32 {
    let mut x = 1;
    for d in 1..=num1 {
        if (num1 % d == 0) && (num2 % d == 0) {
            x = d;
        }
    }
    x
}

fn main() {
    for y in 2..101 {
        if prime(y) {
            println!("Number {} is prime.", y);
        }
    }
    let y = 2;
    let z = 4;

    println!("\n");

    if common_divisor(y, z) == 1 {
        println!("Numbers {} and {} are coprime.", y, z);
    } else {
        println!("Numbers {} and {} are not coprime.", y, z);
    }
    println!("\n");

    for y in 0..=98 {
        if y == 98 {
            println!("{} bottles of beer on the wall,", 99 - y);
            println!("{} bottles of beer.", 99 - y);
            println!("Take one down, pass it around,");
            println!("No bottles of beer on the wall.\n");
        } else {
            println!("{} bottles of beer on the wall,", 99 - y);
            println!("{} bottles of beer.", 99 - y);
            println!("Take one down, pass it around,");
            println!("{} bottles of beer on the wall.\n", 98 - y);
        }
    }
}
