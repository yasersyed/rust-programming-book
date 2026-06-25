fn main() {
    println!("Hello, world!");
    another_function(100);
    print_labeled_measurement(5,'h');
    is_an_expression();
    let five = returns_a_5();
    println!("returned a five: {five}");
    let x = plus_one(five);
    println!("plus one of five is :{x}");
}

fn another_function(x: i32) {
    println!("value of x is {x}");
}

fn print_labeled_measurement(value: i32, unit_label: char) {
    println!("The measurement is: {value}{unit_label}");
}

fn is_an_expression() {
    let y = {
        let x = 3;
        x + 1
    };

    println!("the value of y is : {y}");
}

fn returns_a_5() -> i32 {
    5
}

fn plus_one(x: i32) -> i32 {
    x + 1
}
