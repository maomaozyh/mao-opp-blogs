# blog_os

《Writing an OS in Rust》（https://os.phil-opp.com）教程跟写项目 —— **第二版全系列已完成**。

> 归属声明：本项目基于 Philipp Oppermann 的 [blog_os](https://github.com/phil-opp/blog_os)
> 教程代码（MIT / Apache-2.0 双许可）移植适配（Rust 2024 edition + 新版依赖），
> 仅作学习用途，遵循原项目许可。

## 当前进度

- [x] 第 1 篇：独立式可执行程序（bare-metal `no_std` 骨架）
- [x] 第 2 篇：最小 Rust 内核 —— VGA 文本缓冲区（0xb8000）打印 "Hello World!"
- [x] 第 3 篇：VGA 文本模式 —— `Writer` 安全抽象 + `print!`/`println!` 宏 + 行缓冲滚动
- [x] 第 4 篇：测试 —— 自定义 test framework + 串口输出 + QEMU 自动退出（isa-debug-exit）
- [x] 第 5 篇：CPU 异常 —— IDT、断点异常、页故障处理器
- [x] 第 6 篇：双重故障 —— GDT/TSS/IST 独立栈，栈溢出测试通过
- [x] 第 7 篇：硬件中断 —— 8259 PIC、定时器中断、键盘中断（scancode 队列）
- [x] 第 8 篇：分页 —— 四级页表遍历、虚拟地址翻译、BootInfo 帧分配器
- [x] 第 9 篇：内核堆 —— 固定大小块（FSB）分配器 + `#[global_allocator]`
- [x] 第 10 篇（async-await）：async/await 协作多任务 —— Task/TaskId、SimpleExecutor（dummy waker 教学）、ScancodeStream（Stream trait + AtomicWaker 唤醒）、TaskWaker + waker_cache Executor + 空闲 hlt 优化；与博客终版代码 1:1 对齐，另加定时器 async 驱动

## 测试与验证（全部通过）

```
cargo +nightly test    # EXIT=0，10/10 通过：
# lib:    test_breakpoint_exception / test_println_simple / test_println_many / test_println_output
# bin:    trivial_assertion
# 集成:   basic_boot::test_println / heap_allocation::{simple_allocation,large_vec,many_boxes}
#         should_panic::should_fail / stack_overflow::stack_overflow
```

真机验证：QEMU 启动完整内核，截屏确认堆地址输出、Rc 引用计数、
"It did not crash!" 与定时器任务持续打点（`boot_final.png`）。

## 构建与运行

```bash
rustup toolchain install nightly --profile minimal --component llvm-tools-preview --component rust-src
cargo +nightly install bootimage
# QEMU 安装于 C:\Program Files\qemu（需加入 PATH）

cargo +nightly run        # QEMU 运行内核
cargo +nightly test       # QEMU 跑全部单元/集成测试
cargo +nightly bootimage  # 产出 target/x86_64-blog_os/debug/bootimage-blog_os.bin
```

## 源码结构

| 模块 | 对应篇章 |
|---|---|
| `src/main.rs` | 内核入口 + 堆演示 + async 任务 |
| `src/lib.rs` | init / 测试框架 / QEMU 退出 |
| `src/vga_buffer.rs` | 第 3 篇 |
| `src/serial.rs` | 第 4 篇 |
| `src/interrupts.rs` | 第 5/7 篇（IDT/PIC/中断处理器） |
| `src/gdt.rs` | 第 6 篇（TSS/IST） |
| `src/memory.rs` | 第 8 篇 |
| `src/allocator.rs` | 第 9 篇 |
| `src/driver/timer.rs` + `src/task/{executor,simple_executor,keyboard}.rs` | 第 10 篇 |
| `src/once_cell.rs` | 自写的中断安全 OnceCell（替代旧版 conquer-once） |
