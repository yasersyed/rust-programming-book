fn main() {
    let number = 3;

    if number < 5 {
        println!("condition was true");
    } else {
        println!("condition was false");
    }

    let number = 6;

    if number % 4 == 0 {
        println!("number is divisible by 4");
    } else if number % 3 == 0 {
        println!("number is divisible by 3");
    } else if number % 2 == 0 {
        println!("number is divisible by 2");
    } else {
        println!("number is not divisible by 4, 3, or 2");
    }

    // since if is an expression, it can return values to a statement
    let condition = true;
    let number = if condition { 5 } else { 6 };
    println!("the value of number is: {number}");

    // loop
    let mut counter = 0;

    let result = loop {
        counter += 1;
        if counter == 10 {
            break counter * 2;
        }
    };

    println!("the result is {result}");

    // nested loop and Disambiguating with Loop Labels - loop labels must begin with a single quote
    println!("nested loop and Disambiguating with Loop Labels - loop labels must begin with a single quote");
    let mut count = 0;
    'counting_up: loop {
        println!("count: {count}");
        let mut remaining = 10;
        
        loop {
            println!("remaining: {remaining}");
            if remaining == 9 {
                break;
            }
            if count == 2 {
                break 'counting_up;
            }
            remaining -= 1;
        }
        count += 1;
    }
    println!("end count: {count}");

    //while
    println!("while conditional loop"); 
    let mut num = 3;
    while num != 0 {
        println!("number: {num}");
        num -= 1;
    }
    println!("LIFTOFF");

    //for loop
    let a = [10,20,30,40,50];
    println!("for loop iterating an array");
    for element in a {
        println!("the value is: {element}");
    }

    // for loop with range
    println!("for loop with range");
    for number in 1..4 {
        println!("{number}");
    }

    //for loop with range reversed
    println!("for loop with range reversed"); 
    for number in (1..4).rev() {
        println!("{number}");
    }
}
