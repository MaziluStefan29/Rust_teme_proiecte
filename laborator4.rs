fn is_prime(n: u16) -> bool {
    if n < 2 {
        return false;
    }
    if n == 2 || n == 3 {
        return true;
    }
    if n % 2 == 0 || n % 3 == 0 {
        return false;
    }
    let mut i: u32 = 5;
    while i * i <= n as u32 {
        if (n as u32) % i == 0 || (n as u32) % (i + 2) == 0 {
            return false;
        }
        i += 6;
    }
    true
}

fn next_prime(x: u16) -> Option<u16> {
    let mut candidate = x.checked_add(1)?;
    loop {
        if is_prime(candidate) {
            return Some(candidate);
        }
        candidate = candidate.checked_add(1)?;
    }
}

fn checked_add_panic(a: u32, b: u32) -> u32 {
    match a.checked_add(b) {
        Some(res) => res,
        None => panic!("Overflow add"),
    }
}

fn checked_mul_panic(a: u32, b: u32) -> u32 {
    match a.checked_mul(b) {
        Some(res) => res,
        None => panic!("Overflow mul"),
    }
}

#[derive(Debug)]
enum MathError {
    AddOverflow,
    MulOverflow,
}

fn checked_add(a: u32, b: u32) -> Result<u32, MathError> {
    a.checked_add(b).ok_or(MathError::AddOverflow)
}

fn checked_mul(a: u32, b: u32) -> Result<u32, MathError> {
    a.checked_mul(b).ok_or(MathError::MulOverflow)
}

fn compute(a: u32, b: u32, c: u32) -> Result<u32, MathError> {
    let sum = checked_add(a, b)?;
    let prod = checked_mul(sum, c)?;
    Ok(prod)
}

#[derive(Debug)]
enum CharError {
    NotAscii,
    NotDigit,
    NotBase16Digit,
    NotLetter,
    NotPrintable,
}

fn to_uppercase(c: char) -> Result<char, CharError> {
    if !c.is_alphabetic() {
        return Err(CharError::NotLetter);
    }
    Ok(c.to_ascii_uppercase())
}

fn to_lowercase(c: char) -> Result<char, CharError> {
    if !c.is_alphabetic() {
        return Err(CharError::NotLetter);
    }
    Ok(c.to_ascii_lowercase())
}

fn print_char(c: char) -> Result<(), CharError> {
    if c.is_control() {
        return Err(CharError::NotPrintable);
    }
    println!("{}", c);
    Ok(())
}

fn char_to_number(c: char) -> Result<u32, CharError> {
    if !c.is_ascii() {
        return Err(CharError::NotAscii);
    }
    c.to_digit(10).ok_or(CharError::NotDigit)
}

fn char_to_number_hex(c: char) -> Result<u32, CharError> {
    if !c.is_ascii() {
        return Err(CharError::NotAscii);
    }
    c.to_digit(16).ok_or(CharError::NotBase16Digit)
}

fn print_error(err: CharError) {
    match err {
        CharError::NotAscii => println!("Nu e ASCII"),
        CharError::NotDigit => println!("Nu e cifra"),
        CharError::NotBase16Digit => println!("Nu e cifra hex"),
        CharError::NotLetter => println!("Nu e litera"),
        CharError::NotPrintable => println!("Nu e printabil"),
    }
}

struct Product {
    name: &'static str,
    stock: u32,
    price: f64,
}

#[derive(Debug)]
enum OrderError {
    NotFound,
    InvalidQuantity,
    NoStock,
}

fn find_product<'a>(inventory: &'a [Product], name: &str) -> Option<&'a Product> {
    inventory.iter().find(|p| p.name == name)
}

fn order_total(inventory: &[Product], name: &str, qty: u32) -> Result<f64, OrderError> {
    if qty == 0 {
        return Err(OrderError::InvalidQuantity);
    }
    let product = find_product(inventory, name).ok_or(OrderError::NotFound)?;
    if product.stock < qty {
        return Err(OrderError::NoStock);
    }
    Ok(product.price * (qty as f64))
}

fn main() {
    let mut current: u16 = 65500;
    while let Some(prime) = next_prime(current) {
        println!("{}", prime);
        current = prime;
    }
    println!("{:?}", next_prime(current));

    println!("{}", checked_add_panic(100, 200));
    println!("{}", checked_mul_panic(50, 40));

    println!("{:?}", compute(10, 20, 3));
    println!("{:?}", compute(u32::MAX, 1, 2));
    println!("{:?}", compute(u32::MAX / 2, 10, 3));

    println!("{:?}", to_uppercase('a'));
    println!("{:?}", to_lowercase('Z'));
    let _ = print_char('@');
    println!("{:?}", char_to_number('7'));
    println!("{:?}", char_to_number_hex('F'));

    if let Err(e) = to_uppercase('5') { print_error(e); }
    if let Err(e) = to_lowercase('!') { print_error(e); }
    if let Err(e) = print_char('\n') { print_error(e); }
    if let Err(e) = char_to_number('ă') { print_error(e); }
    if let Err(e) = char_to_number('x') { print_error(e); }
    if let Err(e) = char_to_number_hex('G') { print_error(e); }

    let inventory = [
        Product { name: "Laptop", stock: 5, price: 3500.0 },
        Product { name: "Mouse", stock: 20, price: 120.0 },
    ];
    println!("{:?}", order_total(&inventory, "Laptop", 2));
    println!("{:?}", order_total(&inventory, "Tastatura", 1));
    println!("{:?}", order_total(&inventory, "Laptop", 10));

    let _ = checked_add_panic(u32::MAX, 1);
}