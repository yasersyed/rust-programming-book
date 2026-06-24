fn main() {
    //addition
    let sum:u32 = 5 + 10;
    println!("sum is: {sum}");

    // subtraction
    let difference:f32 = 95.5 - 4.3;
    println!("sub is: {difference}");

    // multiplication
    let product:i32 = -4 * 30;
    println!("product is: {product}");

    // division
    let quotient:f32 = 56.7 / 32.2;
    println!("quotient: {quotient}");
    let truncated:i32 = -5 / 3; // Results in -1
    println!("truncated: {truncated}");
    // remainder
    let remainder:u32 = 43 % 5;
    println!("remainder: {remainder}");

    let heart_eyed_cat:char = '😻';
    println!("cat char: {heart_eyed_cat}");

    //compound types - tuples and arrays
    //tuples
    let tup: (i32,f64,u8) = (500, 6.4, 1);
    let (x, y, z) = tup;
    println!("value of x: {x} from tuple: {}", tup.0);

    let six_point_four = tup.1;
    println!("value of y: {y} from tuple: {}",tup.1);

    //arrays
    let a = [1; 5]; //create an array of index 5 and fill it with 1
    println!("a: {}", a[4]);
}
