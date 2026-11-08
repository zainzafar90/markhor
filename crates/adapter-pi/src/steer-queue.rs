use std::collections::VecDeque;

use markhor_contract::adapter::SteerInput;
use markhor_contract::agent_input_limits::MAX_QUEUED_LINES;
use markhor_contract::ids::CommandId;

use crate::wire::steer_line;

pub fn line_bytes(steer: &SteerInput) -> usize {
    steer_line(&steer.text).len() + 1
}

/* pi answers one prompt submission at a time */
#[derive(Debug, Default)]
pub struct SteerQueue {
    waiting: VecDeque<SteerInput>,
    held_by_pi: VecDeque<CommandId>,
    unanswered: Option<CommandId>,
    prompt_taken: bool,
    waiting_bytes: usize,
}

impl SteerQueue {
    pub fn push(&mut self, steer: SteerInput) {
        self.waiting_bytes += line_bytes(&steer);
        self.waiting.push_back(steer);
    }

    /* serialized bytes not yet handed to stdin */
    pub fn waiting_bytes(&self) -> usize {
        self.waiting_bytes
    }

    pub fn is_full(&self) -> bool {
        self.waiting.len() >= MAX_QUEUED_LINES
    }

    /* next steer, once pi answered the last */
    pub fn next(&mut self) -> Option<SteerInput> {
        if self.unanswered.is_some() {
            return None;
        }

        let steer = self.waiting.pop_front()?;

        self.waiting_bytes -= line_bytes(&steer);

        self.held_by_pi.push_back(steer.command_id);
        self.unanswered = Some(steer.command_id);

        Some(steer)
    }

    pub fn awaiting_answer(&self) -> bool {
        self.unanswered.is_some()
    }

    /* Some: pi refused it; it never lands */
    pub fn on_answer(&mut self, accepted: bool) -> Option<CommandId> {
        let command_id = self.unanswered.take()?;

        if accepted {
            return None;
        }

        let index = self
            .held_by_pi
            .iter()
            .position(|held| *held == command_id)?;

        self.held_by_pi.remove(index)
    }

    /* the first user message is the prompt */
    pub fn on_user_message(&mut self) -> Option<CommandId> {
        if !self.prompt_taken {
            self.prompt_taken = true;

            return None;
        }

        self.held_by_pi.pop_front()
    }

    pub fn held_by_pi(&self) -> bool {
        !self.held_by_pi.is_empty()
    }

    pub fn cleared(&mut self) {
        self.held_by_pi.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn steers(count: usize) -> (SteerQueue, Vec<CommandId>) {
        let mut queue = SteerQueue::default();
        let ids: Vec<CommandId> = (0..count).map(|_| CommandId::new_v7()).collect();

        for (index, command_id) in ids.iter().enumerate() {
            queue.push(SteerInput {
                command_id: *command_id,
                text: format!("steer {index}"),
            });
        }

        (queue, ids)
    }

    fn written(queue: &mut SteerQueue) -> Option<CommandId> {
        queue.next().map(|steer| steer.command_id)
    }

    #[test]
    fn waiting_steers_are_charged_by_their_serialized_bytes() {
        let (mut queue, _) = steers(0);
        let steer = SteerInput {
            command_id: CommandId::new_v7(),
            text: "\"".repeat(10),
        };
        let bytes = line_bytes(&steer);

        queue.push(steer);

        assert!(bytes > 10 + 1);
        assert_eq!(queue.waiting_bytes(), bytes);

        queue.next();

        assert_eq!(queue.waiting_bytes(), 0);
    }

    #[test]
    fn the_waiting_list_fills_at_the_limit() {
        let (mut queue, _) = steers(MAX_QUEUED_LINES - 1);

        assert!(!queue.is_full());

        queue.push(SteerInput {
            command_id: CommandId::new_v7(),
            text: "last".to_owned(),
        });

        assert!(queue.is_full());
    }

    #[test]
    fn only_one_steer_is_in_flight_until_pi_answers_it() {
        let (mut queue, ids) = steers(2);

        assert_eq!(written(&mut queue), Some(ids[0]));
        assert_eq!(written(&mut queue), None, "first is unanswered");
        assert_eq!(queue.on_answer(true), None);
        assert_eq!(written(&mut queue), Some(ids[1]));
        assert_eq!(written(&mut queue), None);
    }

    #[test]
    fn steers_land_in_order_after_the_turns_own_prompt() {
        let (mut queue, ids) = steers(3);

        for _ in 0..3 {
            written(&mut queue);
            queue.on_answer(true);
        }

        assert_eq!(queue.on_user_message(), None, "the prompt itself");
        assert_eq!(queue.on_user_message(), Some(ids[0]));
        assert_eq!(queue.on_user_message(), Some(ids[1]));
        assert_eq!(queue.on_user_message(), Some(ids[2]));
        assert_eq!(queue.on_user_message(), None);
        assert!(!queue.held_by_pi());
    }

    #[test]
    fn a_refused_steer_is_never_delivered_and_frees_the_next() {
        let (mut queue, ids) = steers(2);

        queue.on_user_message();
        written(&mut queue);

        assert_eq!(queue.on_answer(false), Some(ids[0]));
        assert!(!queue.held_by_pi());
        assert_eq!(written(&mut queue), Some(ids[1]));
        assert_eq!(queue.on_user_message(), Some(ids[1]));
    }

    #[test]
    fn a_steer_that_lands_before_its_answer_is_not_refused_later() {
        let (mut queue, ids) = steers(1);

        queue.on_user_message();
        written(&mut queue);

        assert_eq!(queue.on_user_message(), Some(ids[0]));
        assert!(queue.awaiting_answer());
        assert_eq!(queue.on_answer(false), None);
        assert!(!queue.awaiting_answer());
    }

    #[test]
    fn a_stray_answer_with_nothing_in_flight_changes_nothing() {
        let (mut queue, _) = steers(0);

        assert_eq!(queue.on_answer(false), None);
        assert!(!queue.held_by_pi());
    }
}
