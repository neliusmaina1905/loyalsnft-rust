//
//  EmptyMyNFTView.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 17/06/2026.
//

import SwiftUI

struct EmptyView: View {
    var message: String = "You haven't saved or bought any collections yet."
    var body: some View {
        VStack(
            spacing: 8
        ) {
            LottieAnimation(
                fileName: "NoNFTs",
                autoPlay: true,
                loopCount: 2,
                loop: false
            )
            .frame(
                width: 118,
                height: 118
            )
            .clipped()
            
            Text(
            message
            )
            .font(
                .rubik(
                    .caption
                )
            )
            .fontWeight(
                .medium
            )
            .foregroundStyle(
                .secondary
            )
            .multilineTextAlignment(
                .center
            )
            .frame(
                maxWidth: .infinity,
                alignment: .center
            )
        }
        .padding(
            .horizontal,
            24
        )
        .padding(
            .vertical,
            10
        )
        .frame(
            maxWidth: .infinity
        )
    }
}

#Preview {
    EmptyView()
        .padding()
}
