fn main() {
    let mut x = 5;
    println!("The value of x is: {x}");
    x = 6; //variable are immutable in rust
    println!("The value of x is: {x}");
    // const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3; const can be in global scope

    // Shadowing
    let x = 5;
    let x = x + 1;
    {
        let x = x * 2;
        println!("The value of x in the inner scope is: {x}");
    }
    println!("The value of x is {x}");
    // scalar value are the value which are single e.g. floats,int,bool,char etc
    // Tuples
    let tup: (i32, f64, u8) = (200, 7.9, 1);
    let (x, y, z) = tup;
    println!("The value of y is: {y}");
    println!("The value of x is: {x}");
    println!("The value of z is: {z}");

    //Arrays
    let arr: [i32; 5] = [1, 2, 3, 4, 5];
    let first = arr[2];
    let third = arr[3];
    println!("{first},{third} are pieces");

    blue_batch(8);
}

// parameters
fn blue_batch(x: i32) {
    println!("The value of x is {x}");
}
