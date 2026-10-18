/*fn add_chars_n( s : String , c : char , n : i32) -> String
{
    for d in 0..n 
    {
        s.push(c);
    }
    s

}*/ // pentru problema 1


fn add_chars_n_2( s : & mut String , c : char , n : i32)
{
    for d in 0..n 
    {
        s.push(c);
    }
}

fn add_space (s: &mut String, n : i32)
{
    for _ in 0..n
    {
        s.push(' ');
    }
}

fn add_str(s: &mut String, series : &str)
{
    for c in series.chars(){
        s.push(c);
    }
}

fn add_integer(s : &mut String, mut num : u64)
{
    if num == 0 {
        s.push('0');
        return;
    }
}





fn main() {


    /*let mut s = String::from("");
    let mut i = 0;
    while i < 26 {
        let c = (i as u8 + b'a') as char;
        s = add_chars_n(s, c, 26 - i);

        i += 1;
    }

    print!("{}", s);*/ // pentru problema 1


    let mut s = String::from("");
    let mut i = 0;
    while i < 26 {
        let c = (i as u8 + b'a') as char;
        add_chars_n_2( & mut s, c, 26 - i);

        i += 1;
    }

    print!("{}", s);


}