//
//  BuySheetActionView.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 24/06/2026.
//

import SwiftUI

struct BuySheetActionView: View {
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    
    var name: String = "Send"
    var imageName: String = "chevron.up.2"
    var description: String = "Transfer tokens or collectibles to any Avalanche or other EVM addresses"
    var backgroundColor: Color = .accentColor
    var isVisible: Bool = false
    var animationDelay: Double = 0
    
    var onTapAction: (() -> Void)?

    
    var body: some View {
        Button {
            onTapAction?()
        } label: {
            ZStack(alignment: .topLeading) {
                HStack(alignment: .top, spacing: 12) {
                    Image(systemName: imageName)
                        .font(.system(size: 18, weight: .semibold))
                        .symbolRenderingMode(.monochrome)
                        .foregroundStyle(.white)
                        .frame(width: 40, height: 40)
                        .background(backgroundColor, in: Circle())
                        .rotationEffect(
                            .degrees(isVisible || reduceMotion ? 0 : -180)
                        )
                        .animation(
                            reduceMotion
                                ? nil
                                : .spring(duration: 0.6, bounce: 0.25)
                                    .delay(animationDelay + 0.08),
                            value: isVisible
                        )
                    
                    VStack(alignment: .leading, spacing: 4) {
                        Text(name)
                            .font(.rubik(.headline))
                            .foregroundStyle(.primary)
                        Text(description)
                            .font(.rubik(.body))
                            .foregroundStyle(.secondary)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                }
                .padding(14)
            }
            .frame(maxWidth: .infinity, minHeight: 100, alignment: .topLeading)
            .contentShape(Rectangle())
        }
        .buttonStyle(GrowButtonStyle())
    }
}

#Preview {
    ZStack {
        BuySheetActionView()
            .padding()
    }
    .frame(maxWidth: .infinity)
    .frame(height: 500)
}
