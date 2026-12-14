use std::io::Write;

use anyhow::Context;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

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
struct Init {
    pub node_id: String,
    pub node_ids: Vec<String>,
}

pub trait Node<MessageType> {
    fn step<W: Write>(&mut self, input: Message<MessageType>, output: &mut W)
    -> anyhow::Result<()>;

    fn reply<W: Write>(
        &mut self,
        request: &Message<MessageType>,
        message_type: MessageType,
        output: &mut W,
    ) -> anyhow::Result<()>;
}

pub fn main_loop<S, MessageType>(mut state: S) -> anyhow::Result<()>
where
    S: Node<MessageType>,
    MessageType: DeserializeOwned,
{
    let stdin = std::io::stdin().lock();
    let inputs = serde_json::Deserializer::from_reader(stdin).into_iter::<Message<MessageType>>();

    let mut stdout = std::io::stdout().lock();

    for input in inputs {
        let input = input.context("Maelstrom STDIN failed to be deserialized")?;
        state
            .step(input, &mut stdout)
            .context("Node step function call")?;
    }

    Ok(())
}
