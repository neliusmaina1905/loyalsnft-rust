//
//  NFTQuickSheetView.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 16/06/2026.
//

import SwiftUI

struct NFTQuickSheetView: View {
    var title: String = "CloneX #12497"
    var collectionName: String = "Clone X - X"
    var creatorName: String = "Takashi Murakami"
    var imageName: String = "nft"
    var price: Float = 7.20
    var currency: String = "ETH"
    var isSaved: Bool = false
    var isExpanded: Bool = false

    var onPurchase: (() -> Void)?
    var onBid: (() -> Void)?
    var onSave: (() -> Void)?
    var onOpenDetails: (() -> Void)?

    private let nftDescription = "A chubby, cute, and delightfully waddling digital bird navigating the freezing wastelands of the Metaverse. Pudgy Penguin #1 features an exclusive, one-of-a-kind look with rare attributes."

    private var contentHorizontalPadding: CGFloat { 22 }
    private var artworkHorizontalPadding: CGFloat { 22 }
    private var artworkOverlayPadding: CGFloat { 18 }

    var body: some View {
        GeometryReader { geometry in
            VStack(spacing: 0) {
                dragHandle

                VStack(spacing: isExpanded ? 14 : 22) {
                    artwork(height: artworkHeight(for: geometry.size.height))
                        .padding(.horizontal, artworkHorizontalPadding)

                    if isExpanded {
                        descriptionText
                            .padding(.horizontal, contentHorizontalPadding)
                            .transition(.opacity.combined(with: .move(edge: .top)))
                    }

                    details
                        .padding(.horizontal, contentHorizontalPadding)
                }
                .padding(.top, 4)

                Spacer(minLength: 12)

                actions(availableWidth: geometry.size.width - contentHorizontalPadding * 2)
                    .padding(.horizontal, contentHorizontalPadding)
                    .padding(.bottom, 18)
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
            .background(Color(.secondarySystemBackground))
        }
        .animation(.spring(response: 0.42, dampingFraction: 0.86), value: isExpanded)
    }

    private var dragHandle: some View {
        Capsule()
            .fill(Color.secondary.opacity(0.45))
            .frame(width: 54, height: 5)
            .padding(.top, 8)
            .padding(.bottom, 12)
    }

    private func artworkHeight(for sheetHeight: CGFloat) -> CGFloat {
        min(300, max(250, sheetHeight * 0.48))
    }

    private func artwork(height: CGFloat) -> some View {
        let cornerRadius: CGFloat = 18

        return ZStack(alignment: .top) {
            Image(imageName)
                .resizable()
                .scaledToFill()
                .frame(maxWidth: .infinity)
                .frame(height: height)
                .clipped()
                .clipShape(RoundedRectangle(cornerRadius: cornerRadius, style: .continuous))
                .overlay {
                    LinearGradient(
                        colors: [.black.opacity(0.22), .clear, .black.opacity(0.12)],
                        startPoint: .top,
                        endPoint: .bottom
                    )
                    .clipShape(RoundedRectangle(cornerRadius: cornerRadius, style: .continuous))
                }

            HStack(alignment: .top) {
                creatorBadge
                Spacer()
                currencyBadge
            }
            .padding(artworkOverlayPadding)
        }
    }

    private var creatorBadge: some View {
        HStack(spacing: 10) {
            ZStack(alignment: .bottomTrailing) {
                Image("icon")
                    .resizable()
                    .scaledToFill()
                    .frame(width: 54, height: 54)
                    .clipShape(Circle())

                Image(systemName: "checkmark.seal.fill")
                    .font(.system(size: 16, weight: .semibold))
                    .foregroundStyle(.blue)
                    .background(Color.white, in: Circle())
            }

            VStack(alignment: .leading, spacing: 2) {
                Text(collectionName.uppercased())
                    .font(.rubik(.subheadline))
                    .fontWeight(.semibold)

                Text(creatorName.uppercased())
                    .font(.rubik(.caption))
                    .fontWeight(.medium)
                    .foregroundStyle(.white.opacity(0.88))
            }
            .foregroundStyle(.white)
        }
    }

    private var currencyBadge: some View {
        Image("avax")
            .resizable()
            .scaledToFit()
            .frame(width: 24, height: 24)
            .padding(16)
            .background(.ultraThinMaterial, in: Circle())
    }

    private var descriptionText: some View {
        Text(nftDescription)
            .font(.rubik(.body))
            .foregroundStyle(.secondary)
            .lineLimit(5)
            .fixedSize(horizontal: false, vertical: true)
    }

    private var details: some View {
        VStack(alignment: .leading, spacing: isExpanded ? 12 : 18) {
            Text(title)
                .font(.rubik(isExpanded ? .title : .largeTitle))
                .fontWeight(.medium)
                .foregroundStyle(.primary)
                .lineLimit(1)
                .minimumScaleFactor(0.75)

            HStack(alignment: .bottom, spacing: isExpanded ? 14 : 24) {
                VStack(alignment: .leading, spacing: 6) {
                    Text("Current price")
                        .font(.rubik(.subheadline))
                        .foregroundStyle(.secondary)

                    Text("\(price, specifier: "%.2f") \(currency)")
                        .font(.rubik(.title2))
                        .fontWeight(.semibold)
                        .foregroundStyle(.primary)
                        .lineLimit(1)
                        .minimumScaleFactor(0.8)

                    Text("USD 8,614.08")
                        .font(.rubik(.caption))
                        .foregroundStyle(.secondary)
                        .lineLimit(1)
                }
                .frame(maxWidth: .infinity, alignment: .leading)

                VStack(alignment: .leading, spacing: 8) {
                    Text("Ending in")
                        .font(.rubik(.subheadline))
                        .foregroundStyle(.secondary)

                    HStack(spacing: isExpanded ? 8 : 14) {
                        timeColumn(value: "02", label: "Hours")
                        timeColumn(value: "17", label: "Minutes")
                        timeColumn(value: "26", label: "Seconds")
                    }
                }
                .frame(maxWidth: .infinity, alignment: .leading)
            }
        }
    }

    private func actions(availableWidth: CGFloat) -> some View {
        let actionSize: CGFloat = isExpanded ? 52 : 58
        let swipeHeight: CGFloat = isExpanded ? 54 : 58
        let swipeKnobSize: CGFloat = isExpanded ? 42 : 46
        let spacing: CGFloat = 8
        let reservedIconWidth = actionSize * 2 + spacing * 2
        let swipeWidth = max(150, availableWidth - reservedIconWidth)

        return HStack(spacing: spacing) {
            SwipeToStartButton(
                title: "Bid",
                completedTitle: "Bidding",
                iconName: "cart.fill",
                height: swipeHeight,
                knobSize: swipeKnobSize,
            ) {
                onBid?()
            }
            .frame(width: swipeWidth)

            Button {
                onSave?()
            } label: {
                Image(systemName: isSaved ? "bookmark.fill" : "bookmark")
                    .font(.system(size: 22, weight: .medium))
                    .frame(width: actionSize, height: actionSize)
            }
            .foregroundStyle(.primary)
            .background(Color(.tertiarySystemFill), in: Circle())

            Button {
                onOpenDetails?()
            } label: {
                Image(systemName: "arrow.up.right")
                    .font(.system(size: 20, weight: .semibold))
                    .frame(width: actionSize, height: actionSize)
            }
            .foregroundStyle(.primary)
            .background(Color(.tertiarySystemFill), in: Circle())
        }
        .buttonStyle(.plain)
    }

    private func timeColumn(value: String, label: String) -> some View {
        VStack(alignment: .leading, spacing: 4) {
            Text(value)
                .font(.rubik(.title2))
                .fontWeight(.semibold)
                .foregroundStyle(.primary)
                .monospacedDigit()

            Text(label)
                .font(.rubik(.caption))
                .foregroundStyle(.secondary)
                .lineLimit(1)
                .minimumScaleFactor(0.75)
        }
    }
}


#Preview {
    ZStack(alignment: .bottom) {
        Color.black.opacity(0.9)
            .ignoresSafeArea()

        NFTQuickSheetView()
    }
}
#Preview("Expanded") {
    ZStack(alignment: .bottom) {
        Color.black.opacity(0.9)
            .ignoresSafeArea()

        NFTQuickSheetView(isExpanded: false)
    }
}

