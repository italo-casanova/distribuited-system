use anyhow::{Context, bail};
use distribuited_system::*;
use serde::{Deserialize, Serialize};
use std::io::Write;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
#[serde(rename_all = "snake_case")]
enum MessageType {
    Generate,
    GenerateOk {
        id: String,
    },
    Init {
        node_id: String,
        node_ids: Vec<String>,
    },
    InitOk,
}

struct UniqueNode {
    id: usize,
}

impl Node<MessageType> for UniqueNode {
    fn step<W: Write>(
        &mut self,
        input: Message<MessageType>,
        output: &mut W,
    ) -> anyhow::Result<()> {
        match &input.body.message_type {
            MessageType::Init { .. } => {
                let reply_type = MessageType::InitOk;
                self.reply(&input, reply_type, output)?;
            }
            MessageType::Generate {  } => {
                let guid = ulid::Ulid::new().to_string();
                let reply_type = MessageType::GenerateOk { id: guid };
                self.reply(&input, reply_type, output)?;
            }
            MessageType::InitOk { .. } => bail!("recieved unexpected InitOk message"),
            MessageType::GenerateOk { .. } => {}
        }
        Ok(())
    }

    fn reply<W: Write>(
        &mut self,
        request: &Message<MessageType>,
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
    main_loop(UniqueNode { id: 0 })
}
