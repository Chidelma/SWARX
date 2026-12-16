import StatsBridge
import StatsKit
import SwiftUI

struct DeviceListSectionView: View {
    private static var spacing: CGFloat { 8 }
    let model: ReadingModel<DeviceBatteryList>

    var body: some View {
        VStack(alignment: .leading, spacing: Self.spacing) {
            LabeledContent {
                Text(model.menuBarText)
                    .monospacedDigit()
            } label: {
                Text(StatsText.devices)
                    .font(.headline)
            }
            rows
        }
    }

    @ViewBuilder
    private var rows: some View {
        switch model.state {
        case .loaded(let list):
            listRows(list)
        case .failed(let message):
            Text(message)
                .foregroundStyle(.secondary)
        case .waiting:
            EmptyView()
        }
    }

    private func listRows(_ list: DeviceBatteryList) -> some View {
        VStack(alignment: .leading, spacing: Self.spacing) {
            ForEach(list.items, id: \.name) { item in
                LabeledContent(item.name, value: item.percentText)
                    .monospacedDigit()
            }
            if !list.messageText.isEmpty {
                Text(list.messageText)
                    .foregroundStyle(.secondary)
            }
        }
    }
}
