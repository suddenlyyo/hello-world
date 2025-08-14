# Future Demo

这是一个 Rust 异步编程示例项目，用于演示 Future 和 Stream 的使用。

## 目录结构

```
src/
├── main.rs          # 程序入口点，包含基础 Future 示例
└── stream_demo.rs   # Stream 使用示例
```

## 文件说明

### [main.rs](src/main.rs)

程序入口文件，包含基础的 Future 示例：

- 创建和轮询简单的 Future
- 使用 `async`/`await` 语法
- 基础异步任务执行示例

### [stream_demo.rs](src/stream_demo.rs)

Stream 使用示例：

- Stream trait 的基本用法
- 创建和消费 Stream
- Stream 与 Future 的区别
- 异步数据流处理示例

## 运行示例

```bash
# 运行程序
cargo run

# 运行测试（如果有）
cargo test
```

## 相关概念

### Future

Future 是 Rust 中表示异步计算的核心 trait。一个 Future 代表一个可能还没有完成的值，可以在稍后获取。

### Stream

Stream 是 Future 的扩展，代表一个产生多个值的异步序列。与 Iterator 类似，但用于异步场景。

### async/await

Rust 提供了 `async`/`await` 语法糖来简化异步代码的编写，使得异步代码看起来像同步代码一样。