//
//  BuyViewSheet.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 24/06/2026.
//

import SwiftUI

struct BuyViewSheet: View {
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var isVisible = false
    
    private let items = BuySheetViewItemModel.items()
    
    var body: some View {
        VStack {
            ForEach(Array(items.enumerated()), id: \.element.id) { index, item in
                BuySheetActionView(
                    name: item.name,
                    imageName: item.imageName,
                    description: item.description,
                    backgroundColor: item.backgroundColor,
                    isVisible: isVisible,
                    animationDelay: Double(index) * 0.08,
                ) {
                    item.onTapAction?()
                }
                .opacity(isVisible ? 1 : 0)
                .offset(y: isVisible || reduceMotion ? 0 : 18)
                .scaleEffect(isVisible || reduceMotion ? 1 : 0.96)
                .animation(entryAnimation(for: index), value: isVisible)

            }
        }
        .padding(8)
        .padding(.top, 16)
        .onAppear {
            isVisible = true
        }
    }
    
    private func entryAnimation(for index: Int) -> Animation? {
        guard !reduceMotion else { return nil }
        return .spring(duration: 0.45, bounce: 0.2)
            .delay(Double(index) * 0.08)
    }
}

#Preview {
    BuyViewSheet()
}
