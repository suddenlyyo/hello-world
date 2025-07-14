/// 迭代器
/// 迭代器模式允许你对一个序列的项进行某些处理。迭代器（iterator）负责遍历序列中的每一项和决定序列何时结束的逻辑。当使用迭代器时，我们无需重新实现这些逻辑。
/// 在 Rust 中，迭代器是 惰性的（lazy），这意味着在调用方法使用迭代器之前它都不会有效果
/// 核心概念
/// Iterator Trait

/// 所有迭代器必须实现的标准接口

/// 关键方法：next(&mut self) -> Option<Self::Item>

/// 其他方法（如 map/filter）基于 next 提供默认实现

/// 迭代器类型

/// iter()：产生不可变引用（&T）

/// iter_mut()：产生可变引用（&mut T）

/// into_iter()：转移所有权（T）

/// 惰性求值

/// 迭代器适配器（如 map）不立即执行，需消费器触发

/// 消费者（Consumer）

/// 消耗迭代器并产生结果（如 collect, sum）

/// 迭代器适配器（Adapter）

/// 转换迭代器为新的迭代器（如 map, filter, take）
#[test]
pub fn iterator_test() {
    let v = vec![1, 2, 3];
    //创建v 的迭代器
    let v1_iter = v.iter();
    for val in v1_iter {
        eprintln!("val = {:?}", val);
    }
}

///调用 next 方法的方法被称为 消费适配器（consuming adaptors），因为调用他们会消耗迭代器
/// 这个方法获取迭代器的所有权并反复调用 next 来遍历迭代器，因而会消费迭代器。
/// 当其遍历每一个项时，它将每一个项加总到一个总和并在迭代完成时返回总和

#[test]
fn iterator_sum() {
    let v1 = vec![1, 2, 3];

    let v1_iter = v1.iter();

    let total: i32 = v1_iter.sum();

    assert_eq!(total, 6);
}
//在 Iter<'_, T> 中，'_' 是一个生命周期省略符，表示迭代器的生命周期与传入的引用相同。

struct Counter {
    current: u32,
    max: u32,
}

impl Counter {
    fn new(max: u32) -> Self {
        Counter { current: 0, max }
    }
}

impl Iterator for Counter {
    type Item = u32; // 指定迭代元素类型

    fn next(&mut self) -> Option<Self::Item> {
        if self.current < self.max {
            let val = self.current;
            self.current += 1;
            Some(val)
        } else {
            None // 结束迭代
        }
    }
}
