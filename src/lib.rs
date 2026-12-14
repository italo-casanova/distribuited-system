use anyhow::{Context, bail};
use serde::{Deserialize, Serialize};
use std::io::Write;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message<MessageType> {
    pub src: String,
    pub dest: String,
    pub body: Body<MessageType>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Body<MessageType> {
    pub msg_id: Option<usize>,
    pub in_reply_to: Option<usize>,
    #[serde(flatten)]
    pub message_type: MessageType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
#[serde(rename_all = "snake_case")]
enum MessageType {
    Init {
        node_id: String,
        node_ids: Vec<String>,
    },
    InitOk,
    Echo {
        echo: String,
    },
    EchoOk {
        echo: String,
    },
}

struct EchoNode {
    id: usize,
}

impl EchoNode {
    pub fn step<W: Write>(&mut self, input: Message, output: &mut W) -> anyhow::Result<()> {
        match &input.body.message_type {
            MessageType::Init { .. } => {
                let reply_type = MessageType::InitOk;
                self.reply(&input, reply_type, output)?;
            }
            MessageType::Echo { echo } => {
                let reply_type = MessageType::EchoOk { echo: echo.clone() };
                self.reply(&input, reply_type, output)?;
            }
            MessageType::InitOk { .. } => bail!("recieved unexpected InitOk message"),
            MessageType::EchoOk { .. } => {}
        }
        Ok(())
    }

    fn reply<W: Write>(
        &mut self,
        request: &Message,
        message_type: MessageType,
        output: &mut W,
    ) -> anyhow::Result<()> {
        let reply = Message {
            src: request.dest.clone(),
            dest: request.src.clone(),
            body: Body {
                msg_id: Some(self.id),
                in_reply_to: request.body.msg_id,
                message_type,
            },
        };

        serde_json::to_writer(&mut *output, &reply).context("serialize reply message")?;
        output.write_all(b"\n").context("write trailing newline")?;
        output.flush().context("flush output stream")?;

        self.id += 1;
        Ok(())
    }
}

fn main() -> anyhow::Result<()> {
    let stdin = std::io::stdin().lock();
    let inputs = serde_json::Deserializer::from_reader(stdin).into_iter::<Message>();

    let mut stdout = std::io::stdout().lock();

    let mut state = EchoNode { id: 0 };

    for input in inputs {
        let input = input.context("Maelstrom STDIN failed to be deserialized")?;
        state
            .step(input, &mut stdout)
            .context("Node step function call")?;
    }

    Ok(())
}
