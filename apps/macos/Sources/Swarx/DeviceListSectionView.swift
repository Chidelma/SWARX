import SwarxBridge
import SwarxKit
import SwiftUI

struct DeviceListSectionView: View {
    private static var spacing: CGFloat { 8 }
    let list: DeviceBatteryList

    var body: some View {
        VStack(alignment: .leading, spacing: Self.spacing) {
            Label(SwarxText.devices, systemImage: MeterSymbol.devices)
                .font(.subheadline)
                .foregroundStyle(.secondary)
            ForEach(list.items, id: \.name) { item in
                LabeledContent {
                    Text(item.percentText)
                        .monospacedDigit()
                } label: {
                    Text(item.name)
                        .foregroundStyle(.secondary)
                }
            }
            .font(.caption)
        }
        .labeledContentStyle(SpreadLabeledContentStyle())
        .cardBackground()
    }
}
