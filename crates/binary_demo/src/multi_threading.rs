use std::{sync::Arc, sync::Mutex, sync::mpsc, thread, time::Duration};

#[test]
fn multi_threading_demo() {
    let handle = thread::spawn(|| {
        for i in 1..10 {
            println!("hi number {} from the spawned thread!", i);
            thread::sleep(Duration::from_millis(1));
        }
    });

    for i in 1..5 {
        println!("hi number {} from the main thread!", i);
        thread::sleep(Duration::from_millis(1));
    }
    //调用 join 方法时，它会等待其线程结束
    //通过调用 handle 的 join 会阻塞当前线程直到 handle 所代表的线程结束。
    // 阻塞（Blocking） 线程意味着阻止该线程执行工作或退出
    handle.join().unwrap();
}
///# 使用消息传递在线程间传送数据
///Rust 中一个实现消息传递并发的主要工具是 通道（channel），Rust 标准库提供了其实现的编程概念.
//e.g.在一个线程生成值向通道发送，而在另一个线程会接收值并打印出来
#[test]
fn channel_demo() {
    let (tx, rx) = mpsc::channel();
    //使用 thread::spawn 来创建一个新线程并使用 move 将 tx 移动到闭包中这样新建线程就拥有 tx 了。
    // 新建线程需要拥有通道的发送端以便能向通道发送消息
    thread::spawn(move || {
        let val = String::from("hi");
        tx.send(val).unwrap();
    });
    let received = rx.recv().unwrap();
    println!("Got: {}", received);
}

//使用 Mutex,共享状态并发
#[test]
fn mutex_demo() {
    let m = Mutex::new(5);
    {
        let mut num = m.lock().unwrap();
        *num = 6;
    }
    println!("m = {:?}", m);
}
//启动十个线程，并在各个线程中对同一个计数器值加一
#[test]
fn mutex_demo2() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            let mut num = counter.lock().unwrap();
            *num += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Result: {}", *counter.lock().unwrap());
}
//并行度低
#[test]
fn mutex_demo3() {
    let counter = Arc::new(Mutex::new(0));

    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            let mut num = counter.lock().unwrap();
            *num += 1;
        });
        handle.join().unwrap();
    }

    println!("Result: {}", *counter.lock().unwrap());
}
// 比较和分析

//     线程管理：
//         第一种写法：将所有线程句柄存储在 handles 向量中，最后统一调用 join 方法等待所有线程完成。这种方法适用于需要管理多个线程的情况，特别是当线程数量较多或需要对线程进行进一步处理时。
//         第二种写法：在每次创建线程后立即调用 join 方法，等待当前线程完成后再创建下一个线程。这种方法适用于简单的场景，代码更加简洁，但可能会导致线程之间的并行度降低，因为每个线程必须等待前一个线程完成后才能启动。

//     并行度：
//         第一种写法：所有线程几乎同时启动，提高了并行度，适合需要高度并行的场景。
//         第二种写法：线程依次启动并等待，降低了并行度，但代码更简单。

//     资源管理：
//         第一种写法：需要额外的空间来存储线程句柄，但资源管理更灵活。
//         第二种写法：不需要额外的空间来存储线程句柄，资源管理更简单。

// 结论

//     第一种写法 更适合需要高度并行和灵活线程管理的场景。
//     第二种写法 更适合简单的场景，代码更简洁，但并行度较低。
