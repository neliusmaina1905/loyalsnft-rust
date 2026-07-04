//
//  ProfileBriefCard.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 15/06/2026.
//

import SwiftUI

struct ProfileBriefCard: View {
    var title: String = "Sylus"
    var imageName: String = "icon"
    var description: String = "0xd4f...68cf"
    var isVerified: Bool = true
    
    var onClickCard: (() -> Void)?
    
    var body: some View {
        Button {
            onClickCard?()
        } label: {
            HStack {
                Image(imageName)
                    .resizable()
                    .frame(width: 50, height: 50)
                    .clipShape(Circle())
                    .padding(.leading, 10)
                
                VStack(alignment: .leading) {
                    HStack(spacing: 2) {
                        Text(title)
                            .font(.rubik(.subheadline))
                            .bold()
                            .foregroundColor(.primary)
                        
                        if isVerified {
                            Image(systemName: "checkmark.seal.fill")
                                .resizable()
                                .frame(width: 15, height: 15)
                                .foregroundStyle(.accent)
                        }
                    }
                    
                    Text(description)
                        .font(.rubik(.body))
                        .foregroundStyle(.gray.opacity(0.9))
                }
            }
        }
        .buttonStyle(.plain)
    }
}

#Preview {
    ProfileBriefCard()
}
