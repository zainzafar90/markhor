use std::future::{Future, pending};

/* test seam: input pick order */
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SelectOrder {
    #[default]
    Fair,
    SteerFirst,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Input<D, A, S> {
    Decision(D),
    Answer(A),
    Steer(S),
}

/* a closed input never wins */
async fn open<F: Future>(input: Option<F>) -> F::Output {
    match input {
        Some(input) => input.await,
        None => pending().await,
    }
}

/* a steer may precede a decline */
pub async fn next_input<D, A, S>(
    order: SelectOrder,
    decision: Option<impl Future<Output = D>>,
    answer: Option<impl Future<Output = A>>,
    steer: Option<impl Future<Output = S>>,
) -> Input<D, A, S> {
    match order {
        SelectOrder::Fair => tokio::select! {
            decision = open(decision) => Input::Decision(decision),
            answer = open(answer) => Input::Answer(answer),
            steer = open(steer) => Input::Steer(steer),
        },
        SelectOrder::SteerFirst => tokio::select! {
            biased;
            steer = open(steer) => Input::Steer(steer),
            decision = open(decision) => Input::Decision(decision),
            answer = open(answer) => Input::Answer(answer),
        },
    }
}

#[cfg(test)]
mod tests {
    use tokio::sync::mpsc;

    use super::*;

    #[tokio::test]
    async fn steer_first_serves_a_ready_steer_before_a_ready_decision() {
        let (decisions, mut decided) = mpsc::channel::<u8>(2);
        let (steers, mut steered) = mpsc::channel::<u8>(2);
        let (_answers, mut answered) = mpsc::channel::<u8>(2);

        decisions.try_send(1).unwrap();
        steers.try_send(2).unwrap();

        let input = next_input(
            SelectOrder::SteerFirst,
            Some(decided.recv()),
            Some(answered.recv()),
            Some(steered.recv()),
        )
        .await;

        assert_eq!(input, Input::Steer(Some(2)));
        assert_eq!(decided.try_recv(), Ok(1));
    }

    #[tokio::test]
    async fn a_closed_input_never_wins() {
        let (decisions, mut decided) = mpsc::channel::<u8>(2);
        let (steers, _steered) = mpsc::channel::<u8>(2);

        decisions.try_send(1).unwrap();
        steers.try_send(2).unwrap();

        let input = next_input(
            SelectOrder::SteerFirst,
            Some(decided.recv()),
            None::<std::future::Ready<u8>>,
            None::<std::future::Ready<u8>>,
        )
        .await;

        assert_eq!(input, Input::Decision(Some(1)));
    }
}
