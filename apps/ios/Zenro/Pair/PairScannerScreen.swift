import SwiftUI
import VisionKit

/* QR scan with VisionKit; the first code wins */
struct PairScannerScreen: View {
    let found: (String) -> Void
    let close: () -> Void

    var body: some View {
        ZStack(alignment: .topTrailing) {
            PairScanner(found: { value in
                found(value)
                close()
            })
            .ignoresSafeArea()
            Button(action: close) {
                Image.lucide(.close).resizable().frame(width: 18, height: 18)
                    .padding(12)
                    .foregroundStyle(Color.white)
                    .background(Color.black.opacity(0.6))
                    .clipShape(Circle())
            }
            .padding(16)
            .accessibilityLabel("Close scanner")
        }
        .background(Color.black)
    }
}

private struct PairScanner: UIViewControllerRepresentable {
    let found: (String) -> Void

    func makeCoordinator() -> Coordinator {
        Coordinator(found: found)
    }

    func makeUIViewController(context: Context) -> DataScannerViewController {
        let scanner = DataScannerViewController(
            recognizedDataTypes: [.barcode(symbologies: [.qr])],
            qualityLevel: .balanced,
            recognizesMultipleItems: false,
            isHighFrameRateTrackingEnabled: false,
            isPinchToZoomEnabled: true,
            isGuidanceEnabled: true,
            isHighlightingEnabled: true
        )

        scanner.delegate = context.coordinator
        return scanner
    }

    func updateUIViewController(_ scanner: DataScannerViewController, context: Context) {
        guard !scanner.isScanning else {
            return
        }

        do {
            try scanner.startScanning()
        } catch {
            CoreLog.logger.error("scanner start failed")
        }
    }

    final class Coordinator: NSObject, DataScannerViewControllerDelegate {
        let found: (String) -> Void
        private var done = false

        init(found: @escaping (String) -> Void) {
            self.found = found
        }

        func dataScanner(_ scanner: DataScannerViewController, didAdd items: [RecognizedItem], allItems: [RecognizedItem]) {
            guard !done else {
                return
            }

            for case .barcode(let code) in items {
                if let value = code.payloadStringValue {
                    done = true
                    found(value)
                    return
                }
            }
        }
    }
}
