//
//  SearchedNFTItem.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 21/06/2026.
//

import SwiftUI

struct SearchedNFTItem: View {
    var name: String = "Cool Cats"
    var description: String = "description"
    var imageName: String = "nft"
    var onTap: (() -> Void)?
    
    var body: some View {
        Button {
            onTap?()
        } label: {
            ZStack(alignment: .bottom) {
                Image(imageName)
                    .resizable()
                    .scaledToFill()
                    .frame(width: 170, height: 170)
                    .clipShape(RoundedRectangle(cornerRadius: 16))
                
                LinearGradient(
                    colors: [
                        Color(.systemBackground).opacity(0.018),
                        .clear,
                        Color(.systemBackground).opacity(0.22)
                    ],
                    startPoint: .top,
                    endPoint: .bottom
                )
                .frame(width: 170, height: 170)
                .clipShape(RoundedRectangle(cornerRadius: 16))
                
                VStack {
                    Text(name)
                        .font(.rubik(.subheadline))
                        .lineLimit(1)
                    
                    Text(description)
                        .font(.rubik(.footnote))
                }
                .frame(maxWidth: .infinity)
                .padding(.vertical, 8)
                .background(.thinMaterial)
                .clipShape(RoundedRectangle(cornerRadius: 16))
                .padding(10)
            }
            .frame(width: 170, height: 170)
        }
        .buttonStyle(GrowButtonStyle())
    }
}

#Preview {
    HStack {
        SearchedNFTItem()
        SearchedNFTItem()
    }
    .padding(.horizontal, Layout.screenPadding)
}
