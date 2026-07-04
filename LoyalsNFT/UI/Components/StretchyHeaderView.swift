//
//  StretchyHeaderView.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 25/06/2026.
//

import SwiftUI
import SwiftfulUI

struct StretchyHeaderView: View {
    var title: String = "Sylus A."
    var subtitle: String = "This is all you need to know about me. Nothing"
    var bannerImage: String = "https://mir-s3-cdn-cf.behance.net/project_modules/fs/9f701e188333253.659ab725c6001.png"
    var profileImage: String = "avax"
    
    var shadowColor: Color = .black.opacity(0.9)
    var height: CGFloat = 300
    
    var body: some View {
        Rectangle()
            .opacity(0)
            .overlay {
                ImageLoaderView(urlString: bannerImage)
            }
            .overlay(
                alignment: .bottomLeading,
                content: {
                    HStack {
                        Image(profileImage)
                            .resizable()
                            .frame(width: 70, height: 70)
                            .scaledToFill()
                        
                        VStack(alignment: .leading) {
                            Text(title)
                                .font(.rubik(.title))
                                .lineLimit(1)
                            
                            Text(subtitle)
                                .font(.rubik(.headline))
                        }
                    }
                    .foregroundStyle(
                        .white
                    )
                    .padding(
                        16
                    )
                    .frame(
                        maxWidth: .infinity,
                        alignment: .leading
                    )
                    .background(
                        LinearGradient(
                            colors: [
                                shadowColor.opacity(0),
                                shadowColor
                            ],
                            startPoint: .top,
                            endPoint: .bottom
                        )
                    )
                })
            .asStretchyHeader(
                startingHeight: height
            )
    }
}

#Preview {
    ZStack {
        Color(.systemBackground)
            .ignoresSafeArea()
            
        ScrollView {
            StretchyHeaderView()
        }
        .ignoresSafeArea()
    }
}
