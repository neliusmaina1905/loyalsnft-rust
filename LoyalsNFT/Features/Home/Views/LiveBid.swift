//
//  LiveBid.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 16/06/2026.
//

import SwiftUI

struct LiveBidCard: View {
    var name: String = "Asa Mitaka"
    var description: String = "am88121"
    var imageName: String = "nft"
    var deadline: Date = Calendar.current.date(byAdding: .day, value: 1, to: Date()) ?? .now
    var price: Float = 0.30
    var currency: String = "ETH"
    var bookmarked: Bool = false
    
    var onTapCard: (() -> Void)?
    var onBid: (() -> Void)?
    var onBookMark: (() -> Void)?
    
    @State private var isSheetPresented: Bool = false
    @State private var sheetDetent: PresentationDetent = .custom(NFTQuickSheetDetent.self)

    var body: some View {
        ZStack {
            Image(imageName)
                .resizable()
                .scaledToFill()
                .frame(height: 260)
                .frame(maxWidth: 260)
                .clipped()
            LinearGradient(
                colors: [
                    Color(.systemBackground).opacity(0.38),
                    .clear,
                    Color(.systemBackground).opacity(0.32)
                ],
                startPoint: .top,
                endPoint: .bottom
            )

            VStack(spacing: 0) {
                topContent

                Spacer()

                bidPanel
            }
            .padding(18)
        }
        .frame(maxWidth: 260)
        .frame(height: 260)
        .clipShape(RoundedRectangle(cornerRadius: 16, style: .continuous))
        .contentShape(RoundedRectangle(cornerRadius: 16, style: .continuous))
        .onTapGesture {
            onTapCard?()
            isSheetPresented = true
        }
        .sheet(isPresented: $isSheetPresented) {
            NFTQuickSheetView(
                title: name,
                collectionName: name,
                creatorName: description,
                imageName: imageName,
                price: price,
                currency: currency,
                isSaved: bookmarked,
                isExpanded: sheetDetent == .large,
                onBid: onBid,
                onSave: onBookMark
            )
            .presentationDetents(
                [.custom(NFTQuickSheetDetent.self), .medium],
                selection: $sheetDetent
            )
            .clipShape(
                UnevenRoundedRectangle(
                    topLeadingRadius: 16,
                    bottomLeadingRadius: 58,
                    bottomTrailingRadius: 58,
                    topTrailingRadius: 16,
                    style: .continuous
                )
            )
            .presentationDragIndicator(.hidden)
            .presentationBackground(.clear)
        }
    }

    private var topContent: some View {
        HStack(alignment: .top) {
            VStack(alignment: .leading, spacing: 2) {
                Text(name)
                    .font(.rubik(.subheadline))
                    .fontWeight(.semibold)
                    .foregroundStyle(.primary)

                HStack(spacing: 4) {
                    Text("by")
                        .font(.rubik(.caption))
                        .bold()
                        .foregroundStyle(.secondary)

                    Text(description)
                        .font(.rubik(.subheadline))
                        .fontWeight(.semibold)
                        .foregroundStyle(.secondary)
                }
            }

            Spacer()

            Button {
                onBookMark?()
            } label: {
                Image(systemName: bookmarked ? "heart.fill" : "heart")
                    .font(.system(size: 20, weight: .semibold))
                    .foregroundStyle(.tint)
                    .frame(width: 48, height: 48)
                    .background(.regularMaterial, in: Circle())
            }
            .buttonStyle(.plain)
        }
    }

    private var bidPanel: some View {
        VStack(spacing: 4) {
            VStack(spacing: 2) {
                Text(timeRemainingText)
                    .font(.rubik(.headline))
                    .fontWeight(.semibold)
                    .foregroundStyle(.primary)
            }
        }
        .padding(16)
        .background(.ultraThinMaterial, in: RoundedRectangle(cornerRadius: 46, style: .continuous))
        .background(.ultraThinMaterial, in: RoundedRectangle(cornerRadius: 46, style: .continuous))
    }

    private var timeRemainingText: String {
        let remainingSeconds = max(0, Int(deadline.timeIntervalSinceNow))
        let hours = remainingSeconds / 3_600
        let minutes = (remainingSeconds % 3_600) / 60
        let seconds = remainingSeconds % 60

        return String(format: "%02dh : %02dm : %02ds", hours, minutes, seconds)
    }
}

private struct NFTQuickSheetDetent: CustomPresentationDetent {
    static func height(in context: Context) -> CGFloat? {
        min(620, max(500, context.maxDetentValue * 0.68))
    }
}

#Preview {
    LiveBidCard()
        .padding()
}
