fn main() {
    //mut to make it mutable
    let mut x = 5;
    println!("value of x is: {x}");
    x = 6;
    println!("value of x is: {x}");

    //constants: required datatype must be annotated
    const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;
    println!("constant value of three_hours_in_seconds: {THREE_HOURS_IN_SECONDS}");

    //you can assign y to another variable(even itself), the second assign makes it shadow the first
    let y = 5;
    let y = y + 1;
    //if assigned to another value inside a scope, its contained within the scope - inner shadowing
    {
        let y = y * 2;
        println!("the value of y in the inner scope is: {y}");
    }
    //value will be before scope
    println!("the value of y: {y}");

    //shadowing creates a new variable - so we can also reuse it with different datatypes
    let spaces = "   ";
    println!("spaces is a string: {spaces}");
    let spaces = spaces.len();
    println!("spaces is now an integer: {spaces}");
}
