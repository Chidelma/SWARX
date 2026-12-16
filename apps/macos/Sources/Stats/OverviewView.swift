import StatsKit
import SwiftUI

struct OverviewView: View {
    private static let width: CGFloat = 600
    private static let spacing: CGFloat = 12
    private static let settingsSymbol = "gearshape"
    private static let warningSymbol = "exclamationmark.triangle"
    let state: OverviewState
    let meters: Meters

    var body: some View {
        VStack(alignment: .leading, spacing: Self.spacing) {
            content
            Grid(alignment: .topLeading, horizontalSpacing: Self.spacing, verticalSpacing: Self.spacing) {
                GridRow {
                    MeterCardView(
                        title: StatsText.cpu, symbol: MeterSymbol.cpu,
                        detailNames: [StatsText.user, StatsText.system], model: meters.cpu)
                    MeterCardView(
                        title: StatsText.gpu, symbol: MeterSymbol.gpu,
                        detailNames: [StatsText.memoryInUse, StatsText.highestThisSession], model: meters.gpu)
                }
                GridRow {
                    MeterCardView(
                        title: StatsText.memory, symbol: MeterSymbol.memory,
                        detailNames: [StatsText.used, StatsText.pressure], model: meters.memory)
                    MeterCardView(
                        title: StatsText.network, symbol: MeterSymbol.network,
                        detailNames: [StatsText.download, StatsText.upload, StatsText.interface], model: meters.network)
                }
                GridRow {
                    MeterCardView(
                        title: StatsText.disk, symbol: MeterSymbol.disk,
                        detailNames: [StatsText.read, StatsText.write, StatsText.free], model: meters.disk)
                    batteryCard
                }
            }
            devicesCard
            footer
        }
        .padding()
        .frame(width: Self.width)
    }

    @ViewBuilder
    private var batteryCard: some View {
        if meters.hasBattery {
            MeterCardView(
                title: StatsText.battery, symbol: MeterSymbol.battery,
                detailNames: [StatsText.state, StatsText.timeRemaining], model: meters.battery)
        } else {
            Color.clear
        }
    }

    @ViewBuilder
    private var devicesCard: some View {
        if case .loaded(let list) = meters.devices.state, !list.items.isEmpty {
            DeviceListSectionView(list: list)
        }
    }

    private var footer: some View {
        HStack {
            SettingsLink {
                Label(StatsText.settings, systemImage: Self.settingsSymbol)
            }
            .simultaneousGesture(TapGesture().onEnded { NSApplication.shared.activate() })
            Spacer()
            Button(StatsText.quitStats) {
                NSApplication.shared.terminate(nil)
            }
            .keyboardShortcut("q")
        }
        .controlSize(.small)
    }

    @ViewBuilder
    private var content: some View {
        switch state {
        case .loaded(let overview):
            HostDetailsView(overview: overview)
        case .failed(let message):
            Label(message, systemImage: Self.warningSymbol)
                .foregroundStyle(.secondary)
        }
    }
}
