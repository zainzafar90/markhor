use gpui::{FollowMode, ListAlignment, ListState, SharedString, px};

use crate::api_client::{Block, BlockKind, BlockPage};
use crate::markdown_model::{MdNode, parse_markdown};

const OVERDRAW: f32 = 800.;

pub enum BlockBody {
    User(SharedString),
    Assistant { source: String, nodes: Vec<MdNode> },
    Reasoning(SharedString),
    Tool(SharedString),
    Status(SharedString),
}

pub struct ChatBlock {
    pub block_id: String,
    pub body: BlockBody,
}

pub struct ChatState {
    pub id: String,
    pub blocks: Vec<ChatBlock>,
    pub list: ListState,
    pub next_before: Option<u64>,
    pub loading_older: bool,
    pub loaded_seq: u64,
}

fn first_lines(text: &str, lines: usize) -> SharedString {
    text.lines()
        .take(lines)
        .collect::<Vec<_>>()
        .join("\n")
        .into()
}

fn body_of(kind: BlockKind) -> BlockBody {
    match kind {
        BlockKind::UserText { text } => BlockBody::User(text.into()),
        BlockKind::AssistantText { text } => BlockBody::Assistant {
            nodes: parse_markdown(&text),
            source: text,
        },
        BlockKind::Reasoning { text } => BlockBody::Reasoning(first_lines(&text, 3)),
        BlockKind::Tool {
            name,
            input_preview,
        } => BlockBody::Tool(format!("{name}  {}", first_lines(&input_preview, 2)).into()),
        BlockKind::RunStatus { status } => BlockBody::Status(format!("run {status}").into()),
        BlockKind::Approval { tool_name, status } => {
            BlockBody::Status(format!("approval for {tool_name}: {status}").into())
        }
        BlockKind::Unknown => BlockBody::Status("unsupported block".into()),
    }
}

/* parsed off the main thread */
pub struct LoadedPage {
    pub seq: u64,
    pub journal_generation: u64,
    pub next_before: Option<u64>,
    pub blocks: Vec<ChatBlock>,
}

/* pages arrive newest first */
pub fn prepare_page(mut page: BlockPage) -> LoadedPage {
    page.blocks.sort_by_key(|block| block.ordinal);

    LoadedPage {
        seq: page.seq,
        journal_generation: page.journal_generation,
        next_before: page.next_before,
        blocks: page.blocks.into_iter().map(chat_block).collect(),
    }
}

fn chat_block(block: Block) -> ChatBlock {
    ChatBlock {
        block_id: block.block_id,
        body: body_of(block.kind),
    }
}

impl ChatState {
    pub fn from_page(id: String, page: LoadedPage) -> Self {
        let loaded_seq = page.seq;
        let blocks = page.blocks;
        let list = ListState::new(blocks.len(), ListAlignment::Bottom, px(OVERDRAW));

        list.set_follow_mode(FollowMode::Tail);

        Self {
            id,
            blocks,
            list,
            next_before: page.next_before,
            loading_older: false,
            loaded_seq,
        }
    }

    pub fn prepend_page(&mut self, page: LoadedPage) {
        let older = page.blocks;
        let count = older.len();

        self.blocks.splice(0..0, older);
        self.list.splice(0..0, count);
        self.next_before = page.next_before;
        self.loading_older = false;
    }

    pub fn apply_text(&mut self, block_id: &str, delta: &str) {
        let found = self
            .blocks
            .iter()
            .rposition(|block| block.block_id == block_id);
        let index = match found {
            Some(index) => index,
            None => {
                self.blocks.push(ChatBlock {
                    block_id: block_id.to_owned(),
                    body: BlockBody::Assistant {
                        source: String::new(),
                        nodes: Vec::new(),
                    },
                });
                self.list
                    .splice(self.blocks.len() - 1..self.blocks.len() - 1, 1);
                self.blocks.len() - 1
            }
        };

        if let Some(ChatBlock {
            body: BlockBody::Assistant { source, nodes },
            ..
        }) = self.blocks.get_mut(index)
        {
            source.push_str(delta);
            *nodes = parse_markdown(source);
            self.list.remeasure_items(index..index + 1);
        }
    }
}
