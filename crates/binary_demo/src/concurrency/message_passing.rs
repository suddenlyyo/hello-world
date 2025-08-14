//! 消息传递并发示例
//!
//! 展示如何使用通道在线程间传递消息

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

/// 使用通道在多个线程间传递消息
pub fn channel_example() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let vals = vec![String::from("hi"), String::from("from"), String::from("the"), String::from("thread")];

        for val in vals {
            tx.send(val).unwrap();
            thread::sleep(Duration::from_secs(1));
        }
    });

    for received in rx {
        println!("Got: {}", received);
    }
}

/// 多生产者示例
pub fn multiple_producers() {
    let (tx, rx) = mpsc::channel();
    let tx1 = tx.clone();

    thread::spawn(move || {
        let vals = vec![String::from("hi"), String::from("from"), String::from("the"), String::from("first"), String::from("thread")];

        for val in vals {
            tx1.send(val).unwrap();
            thread::sleep(Duration::from_secs(1));
        }
    });

    thread::spawn(move || {
        let vals = vec![String::from("more"), String::from("messages"), String::from("for"), String::from("you")];

        for val in vals {
            tx.send(val).unwrap();
            thread::sleep(Duration::from_secs(1));
        }
    });

    for received in rx.try_iter() {
        println!("Received: {}", received);
    }

    // 等待一段时间以确保所有消息都被处理
    thread::sleep(Duration::from_secs(5));

    for received in rx.try_iter() {
        println!("Received: {}", received);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_channel() {
        // 这个测试不会验证输出，只是确保代码能正常运行
        channel_example();
    }

    #[test]
    fn test_multiple_producers() {
        multiple_producers();
    }
}
