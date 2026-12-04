use agent_runtime::AgentRuntime;
use std::io::{BufRead, BufReader, BufWriter, Write, stdin, stdout};
use tokio::sync::mpsc::channel;
use tracing::*;

const WELCOME_TEXT: &str = r###"
✦
✧ ✦ ✧
           ✦  /  \  ✦
         ✧  (  ^_^ )  ✧
            \  ╱╲  /
             \/  \/
             /    \
            /      \
           |  ✦━━━━☆
            \      /
             \____/
              /  \
             /    \
            /      \

╔═══════════════════════════════════════════════╗
║   ✦ Magic Agent · 你的命令行智能助手 ✦           ║
╚═══════════════════════════════════════════════╝

特性
───────────────────────────────────────────────
• 多轮对话：理解上下文，连续追问不丢记忆
• 工具调用：自动规划并执行 Shell / 文件 / 检索任务
• 任务编排：拆解复杂目标，分步推进并回报进度
• 即时反馈：流式输出，边思考边执行
• 可扩展：通过 Skill / 插件挂载新能力

输入 /help 查看全部命令，/exit 退出。

"###;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_file(true)
        .with_line_number(true)
        .pretty()
        .init();

    let mut rt = AgentRuntime::new();
    // 此处是agent loop，不断执行内部各个agent的任务和更新状态
    let (tx, rx) = channel::<String>(1);
    tokio::spawn(async move {
        rt.run(rx).await;
    });

    let mut output = BufWriter::new(stdout());
    output.write(WELCOME_TEXT.as_bytes()).unwrap();
    output.flush().unwrap();

    let mut input = BufReader::new(stdin());
    let mut buf = String::new();
    // 此处是不断获取用户的输入
    loop {
        output.write(b"$ ").unwrap();
        output.flush().unwrap();
        buf.clear();
        if let Err(err) = input.read_line(&mut buf) {
            error!("read input failed: {:?}", err);
            break;
        }

        let content = buf.trim();

        if content.eq("/exit") {
            println!("Bye!");
            break;
        }

        if let Err(err) = tx.send(content.to_owned()).await {
            error!("agent runtime receive failed: {:?}", err);
            break;
        }
        output.write(b"\n\r").unwrap();
        output.flush().unwrap();
    }
}
