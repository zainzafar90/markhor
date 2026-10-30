import UIKit

/* S11: the walk lives here so it spans the phone stack and the tablet columns */
extension RootViewController {
    func startCatchUp() {
        guard let away = model.snapshot.away, !away.stops.isEmpty else {
            return
        }

        catchUp = CatchUpWalk(stops: away.stops)
        showBar()
        openCurrentStop()
    }

    private func openCurrentStop() {
        guard let walk = catchUp, let stop = walk.current else {
            endCatchUp()
            return
        }

        catchUpBar.show(walk)
        openChat(id: stop.id)
    }

    @objc func nextStop() {
        catchUp?.advance()
        openCurrentStop()
    }

    @objc func endCatchUp() {
        catchUp = nil
        hideBar()
        model.dismissAway()
    }

    /* the pairing changed: the old walk's chats are not ours any more */
    func dropCatchUp() {
        guard catchUp != nil else {
            return
        }

        catchUp = nil
        hideBar()
    }

    private func showBar() {
        guard catchUpBar.superview == nil else {
            return
        }

        catchUpBar.translatesAutoresizingMaskIntoConstraints = false
        catchUpBar.forward.addTarget(self, action: #selector(nextStop), for: .touchUpInside)
        catchUpBar.finish.addTarget(self, action: #selector(endCatchUp), for: .touchUpInside)
        view.addSubview(catchUpBar)
        NSLayoutConstraint.activate([
            catchUpBar.topAnchor.constraint(equalTo: view.safeAreaLayoutGuide.topAnchor),
            catchUpBar.leadingAnchor.constraint(equalTo: view.leadingAnchor),
            catchUpBar.trailingAnchor.constraint(equalTo: view.trailingAnchor),
            catchUpBar.heightAnchor.constraint(equalToConstant: CatchUpBar.height),
        ])
        setBarInset(CatchUpBar.height)
    }

    private func hideBar() {
        catchUpBar.removeFromSuperview()
        setBarInset(0)
    }

    /* the screens below keep clear of the bar */
    private func setBarInset(_ inset: CGFloat) {
        [phoneStack, listColumn, chatColumn].forEach { $0.additionalSafeAreaInsets.top = inset }
    }
}
