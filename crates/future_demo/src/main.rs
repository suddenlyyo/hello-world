#![allow(dead_code, unused_variables)]

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::{Duration, Instant};

struct Delay {
    when: Instant,
}

impl Future for Delay {
    type Output = &'static str;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        if Instant::now() >= this.when {
            println!("Delay completed");
            Poll::Ready("done")
        } else {
            // 注册唤醒器
            let waker = cx.waker().clone();
            let when = this.when;

            // 在后台线程设置定时器
            std::thread::spawn(move || {
                let now = Instant::now();
                if now < when {
                    std::thread::sleep(when - now);
                }
                waker.wake(); // 唤醒任务
            });

            Poll::Pending
        }
    }
}
#[tokio::main] //使用tokio执行驱动future执行
async fn main() {
    let delay = Delay { when: Instant::now() + Duration::from_secs(2) };
    println!("Waiting for delay...");
    let result = delay.await; // 等待延迟完成
    println!("Result: {}", result);
    println!("Delay finished");
}
mod stream_demo;
