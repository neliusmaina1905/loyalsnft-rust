//
//  TrendingNFTCard.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 17/06/2026.
//

import SwiftUI
import UIKit

struct TrendingNFTCard: View {
    var name: String = "CloneX"
    var floorPrice: Float = 6.88
    var currency: String = "ETH"
    var imageName: String = "nft2"
    var numberOfItems: Int = 20
    var onOpenCollection: (() -> Void)?

    var body: some View {
        ZStack {
            Image(imageName)
                .resizable()
                .scaledToFill()
                .frame(height: 300)
                .frame(maxWidth: .infinity)
                .clipped()

            LinearGradient(
                colors: [
                    Color(.systemBackground).opacity(0.18),
                    .clear,
                    Color(.systemBackground).opacity(0.22)
                ],
                startPoint: .top,
                endPoint: .bottom
            )

            VStack(spacing: 0) {
                topContent

                Spacer()

                footerButtons
            }
            .padding(.horizontal, 14)
        }
        .frame(maxWidth: .infinity)
        .frame(height: 300)
        .clipShape(RoundedRectangle(cornerRadius: 16, style: .continuous))
        .contentShape(RoundedRectangle(cornerRadius: 16, style: .continuous))
    }

    private var topContent: some View {
        HStack(alignment: .top) {
            VStack(alignment: .leading, spacing: 2) {
                Text(name)
                    .font(Font.rubik(.subheadline))
                    .fontWeight(.semibold)
                    .foregroundStyle(.foreground)
                    .lineLimit(1)
                    .minimumScaleFactor(0.8)

                Text("\(floorPrice, specifier: "%.2f") \(currency)")
                    .font(Font.rubik(.footnote))
                    .foregroundStyle(.foreground.opacity(0.9))
                    .lineLimit(1)
            }

            Spacer()

            Image("avax")
                .resizable()
                .frame(width: 40, height: 40)
                .scaledToFill()
                .clipShape(Circle())
        }
        .padding(.top, 14)
    }

    private var footerButtons: some View {
        HStack(spacing: 8) {
            Button {
                print("activity")
            } label: {
                Text("Activity")
                    .frame(maxWidth: .infinity, minHeight: 44)
            }
            .font(.rubik(.headline))
            .foregroundStyle(.white)
            .background(.ultraThinMaterial)
            .clipShape(RoundedRectangle(cornerRadius: 18))

            Button {
                onOpenCollection?()
            } label: {
                HStack {
                    Image(systemName: "rectangle.3.group.fill")
                        .foregroundStyle(Color.accentColor)

                    Text("Collections")
                }
                .frame(maxWidth: .infinity, minHeight: 44)
            }
            .font(.rubik(.headline))
            .foregroundStyle(Color.accentColor)
            .background(.white)
            .clipShape(RoundedRectangle(cornerRadius: 18))
        }
        .padding(.bottom, 14)
    }
}

struct TrendingNFTStackView: View {
    var items: [OpenSeaCollection] = OpenSeaCollection.mockTrendingCollections
    var autoAdvanceSeconds: UInt64 = 10
    var onOpenCollection: ((OpenSeaCollection) -> Void)?

    @State private var activeIndex = 0
    @GestureState private var dragTranslation: CGFloat = 0

    private var visibleItems: [StackedTrendingNFTItem] {
        guard !items.isEmpty else { return [] }

        let visibleCount = min(3, items.count)
        return (0..<visibleCount).map { depth in
            StackedTrendingNFTItem(item: items[index(forDepth: depth)], depth: depth)
        }
    }

    var body: some View {
        ZStack(alignment: .top) {
            ForEach(visibleItems.reversed()) { stackedItem in
                TrendingNFTCard(
                    name: stackedItem.item.name,
                    floorPrice: stackedItem.item.floorPrice,
                    currency: stackedItem.item.listingCurrencySymbol,
                    imageName: stackedItem.item.bannerImageURL,
                    numberOfItems: stackedItem.item.totalSupply
                ) {
                    onOpenCollection?(stackedItem.item)
                }
                .scaleEffect(scale(forDepth: stackedItem.depth), anchor: .top)
                .offset(x: xOffset(forDepth: stackedItem.depth), y: yOffset(forDepth: stackedItem.depth))
                .rotationEffect(rotation(forDepth: stackedItem.depth))
                .opacity(opacity(forDepth: stackedItem.depth))
                .zIndex(Double(items.count - stackedItem.depth))
                .allowsHitTesting(stackedItem.depth == 0)
            }
        }
        .frame(height: 330)
        .contentShape(Rectangle())
        .gesture(dragGesture)
        .animation(.spring(response: 0.45, dampingFraction: 0.84), value: activeIndex)
        .animation(.interactiveSpring(response: 0.28, dampingFraction: 0.86), value: dragTranslation)
        .task(id: activeIndex) {
            await autoAdvanceIfNeeded()
        }
    }

    private var dragGesture: some Gesture {
        DragGesture(minimumDistance: 18)
            .updating($dragTranslation) { value, state, _ in
                state = value.translation.width
            }
            .onEnded { value in
                let threshold: CGFloat = 70
                let predictedOffset = value.translation.width + value.predictedEndTranslation.width * 0.18

                if predictedOffset <= -threshold {
                    advance(forward: true, haptics: true)
                } else if predictedOffset >= threshold {
                    advance(forward: false, haptics: true)
                }
            }
    }

    private func autoAdvanceIfNeeded() async {
        guard items.count > 1 else { return }

        do {
            try await Task.sleep(for: .seconds(autoAdvanceSeconds))
        } catch {
            return
        }

        guard !Task.isCancelled else { return }
        advance(forward: true, haptics: false)
    }

    private func advance(forward: Bool, haptics: Bool) {
        guard items.count > 1 else { return }

        if haptics {
            UIImpactFeedbackGenerator(style: .medium).impactOccurred()
        }

        withAnimation(.spring(response: 0.45, dampingFraction: 0.84)) {
            if forward {
                activeIndex = (activeIndex + 1) % items.count
            } else {
                activeIndex = (activeIndex - 1 + items.count) % items.count
            }
        }
    }

    private func index(forDepth depth: Int) -> Int {
        (activeIndex + depth) % items.count
    }

    private func xOffset(forDepth depth: Int) -> CGFloat {
        guard depth == 0 else { return 0 }
        return dragTranslation
    }

    private func yOffset(forDepth depth: Int) -> CGFloat {
        switch depth {
        case 0:
            return abs(dragTranslation) * 0.02 + 28
        case 1:
            return 8
        default:
            return 0
        }
    }

    private func scale(forDepth depth: Int) -> CGFloat {
        switch depth {
        case 0:
            return 1.0 - min(abs(dragTranslation) / 1800, 0.04)
        case 1:
            return 0.94
        default:
            return 0.88
        }
    }

    private func opacity(forDepth depth: Int) -> Double {
        depth > 1 ? 0.72 : 1
    }

    private func rotation(forDepth depth: Int) -> Angle {
        guard depth == 0 else { return .zero }
        return .degrees(Double(dragTranslation / 24))
    }
}

private struct StackedTrendingNFTItem: Identifiable {
    let item: OpenSeaCollection
    let depth: Int

    var id: String { item.id }
}

#Preview {
    TrendingNFTStackView()
        .padding()
}
