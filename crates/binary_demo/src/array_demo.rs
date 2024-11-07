use std::io;

/**
 * 数组测试demo
 */

#[test]
pub fn array_test() {
    let a = [1, 2, 3, 4, 5];

    println!("Please enter an array index.");

    let mut index = String::new();

    io::stdin()
        .read_line(&mut index)
        .expect("Failed to read line");

    let index: usize = index
        .trim()
        .parse()
        .expect("Index entered was not a number");

    let element = a[index];

    println!(
        "The value of the element at index {} is: {}",
        index, element
    );
    //对于每个元素都相同的情况，还可以通过指定初始值、后跟分号和方括号中的数组长度来初始化数组
    let a = [3; 5];
}

#[test]
pub fn array_test_foreach() {
    let a = [10, 20, 30, 40, 50];
    a.iter().for_each(|x| println!("{}", x));
}

#[test]
pub fn array_test_sum() {
    let a = [1, 2, 3, 4, 5];
    let iter = a.iter();
    let total: i32 = iter.sum();
    assert_eq!(total, 15)
}
