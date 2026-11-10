use markhor_contract::pull_request_stack::PrStack;

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct PullRequestStackPlace {
    /* one-based, parent first */
    pub position: u32,
    pub total: u32,
}

/* longest stack wins, as on the web */
pub fn place_of(stacks: &[PrStack], number: u64) -> Option<PullRequestStackPlace> {
    stacks
        .iter()
        .filter(|stack| stack.items.iter().any(|item| item.number == number))
        .max_by_key(|stack| stack.items.len())
        .and_then(|stack| {
            let index = stack.items.iter().position(|item| item.number == number)?;

            Some(PullRequestStackPlace {
                position: u32::try_from(index + 1).ok()?,
                total: u32::try_from(stack.items.len()).ok()?,
            })
        })
}

#[cfg(test)]
mod tests {
    use markhor_contract::git_status::PrState;
    use markhor_contract::pull_request_stack::PrStackItem;

    use super::*;

    fn stack(numbers: &[u64]) -> PrStack {
        PrStack {
            items: numbers
                .iter()
                .map(|number| PrStackItem {
                    number: *number,
                    title: "t".to_owned(),
                    state: PrState::Open,
                })
                .collect(),
        }
    }

    #[test]
    fn a_member_gets_its_order_in_the_stack() {
        let place = place_of(&[stack(&[4, 5, 6])], 5).unwrap();

        assert_eq!((place.position, place.total), (2, 3));
    }

    #[test]
    fn a_pr_outside_every_stack_has_no_place() {
        assert_eq!(place_of(&[stack(&[4, 5])], 9), None);
        assert_eq!(place_of(&[], 4), None);
    }

    #[test]
    fn the_longest_stack_wins() {
        let place = place_of(&[stack(&[4, 5]), stack(&[3, 4, 5])], 4).unwrap();

        assert_eq!((place.position, place.total), (2, 3));
    }
}
