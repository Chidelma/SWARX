import SwarxKit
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
                        title: SwarxText.cpu, icon: MeterIconImage.view(MeterIcon.cpu, description: SwarxText.cpu),
                        detailNames: [SwarxText.user, SwarxText.system], model: meters.cpu)
                    MeterCardView(
                        title: SwarxText.gpu, icon: MeterIconImage.view(MeterIcon.gpu, description: SwarxText.gpu),
                        detailNames: [SwarxText.memoryInUse, SwarxText.highestThisSession], model: meters.gpu)
                }
                GridRow {
                    MeterCardView(
                        title: SwarxText.memory,
                        icon: MeterIconImage.view(MeterIcon.memory, description: SwarxText.memory),
                        detailNames: [SwarxText.used, SwarxText.pressure], model: meters.memory)
                    MeterCardView(
                        title: SwarxText.network,
                        icon: MeterIconImage.view(MeterIcon.network, description: SwarxText.network),
                        detailNames: [SwarxText.download, SwarxText.upload, SwarxText.interface], model: meters.network)
                }
                GridRow {
                    MeterCardView(
                        title: SwarxText.disk, icon: MeterIconImage.view(MeterIcon.disk, description: SwarxText.disk),
                        detailNames: [SwarxText.read, SwarxText.write, SwarxText.free], model: meters.disk)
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
                title: SwarxText.battery, icon: Image(systemName: MeterSymbol.battery),
                detailNames: [SwarxText.state, SwarxText.timeRemaining], model: meters.battery)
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
                Label(SwarxText.settings, systemImage: Self.settingsSymbol)
            }
            .simultaneousGesture(TapGesture().onEnded { NSApplication.shared.activate() })
            Spacer()
            Button(SwarxText.quitSwarx) {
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
