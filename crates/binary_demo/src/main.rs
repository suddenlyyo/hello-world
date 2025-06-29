#![allow(dead_code, unused_variables, unused_imports, unused_macros)]

mod array_demo;
mod cell_demo;
mod closures_demo;
mod hash_map_demo;
mod hash_set_demo;
mod iterator_demo;
mod macro_demo;
mod multi_threading;
mod num_demo;
mod option_demo;
mod panic_demo;
mod slice_demo;
mod smart_pointers;
mod string_demo;
mod struct_demo;

mod enum_demo;
mod test_demo;
mod trait_demo;
mod tuple_demo;
mod vec_demo;
fn main() {
    //panic_demo::panic_demo_match();
    //panic_demo::panic_demo_unwrap();
    // panic_demo::panic_demo_expect();
    panic_demo::read_username_from_file().unwrap();
    //panic_demo::propagating_panic().unwrap();
}

//region if测试
//最简单的if
#[test]
fn condition_demo1() {
    let number = 3;

    if number != 0 {
        println!("number was something other than zero");
    }
}

//else if
#[test]
fn condition_demo2() {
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
}

//在 let 语句中使用 if
// 因为 if 是一个表达式，我们可以在 let 语句的右侧使用它来将结果赋值给一个变量
#[test]
fn condition_demo3() {
    let condition = true;
    let number = if condition { 5 } else { 6 };
    println!("The value of number is: {}", number);
}

//endregion
//region 循环测试
// Rust 有三种循环：loop、while 和 for
#[test]
fn loop_demo() {
    let mut count = 0;
    loop {
        count += 1;
        println!("循环中");
        if count == 5 {
            println!("跳出循环");
            break;
        }
    }
}

//标记循环后跳出
#[test]
fn loop_demo1() {
    let mut count = 0;
    'counting_up: loop {
        println!("count = {}", count);
        let mut remaining = 10;

        loop {
            println!("remaining = {}", remaining);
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
    println!("End count = {}", count);
}

//循环中返回值
#[test]
fn loop_demo3() {
    let mut counter = 0;

    let result = loop {
        counter += 1;

        if counter == 10 {
            break counter * 2;
        }
    };

    println!("The result is {}", result);
}

#[test]
fn while_demo() {
    let arr = [1, 2, 3];
    let mut index = 0;
    while index < 3 {
        println!("the value is: {}", arr[index]);

        index += 1;
    }
}
#[test]
fn for_demo() {
    let a = [10, 20, 30, 40, 50];

    for element in a {
        println!("the value is: {}", element);
    }
}
//倒计时
#[test]
fn countdown() {
    for number in (1..4).rev() {
        println!("{}!", number);
    }
    println!("LIFTOFF!!!");
}
//endregion
