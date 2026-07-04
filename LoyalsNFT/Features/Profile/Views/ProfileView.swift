//
//  ProfileView.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 28/06/2026.
//

import SwiftUI
import SwiftfulUI

struct ProfileView: View {
    @Environment(\.colorScheme) private var colorScheme
    
    @State private var scrollOffset: CGFloat = 0
    @State private var isDarkMode: Bool = false
    @State private var isBiometrics: Bool = false
    
    private let maxCollapseOffset: CGFloat = 140
    private let maxHeaderHeight: CGFloat = 152
    private let minHeaderHeight: CGFloat = 92
    
    private var cardOpacity: CGFloat {
        colorScheme == .dark ? 0.09 : 0.015
    }
    
    private var collapseProgress: CGFloat {
        min(max(scrollOffset / maxCollapseOffset, 0), 1)
    }
    
    private var easedCollapseProgress: CGFloat {
        collapseProgress * collapseProgress * (3 - 2 * collapseProgress)
    }
    
    private var headerHeight: CGFloat {
        maxHeaderHeight - (easedCollapseProgress * (maxHeaderHeight - minHeaderHeight))
    }
    
    private var profileImageWidth: CGFloat {
        84 - (easedCollapseProgress * 40)
    }
    
    private var profileImageHeight: CGFloat {
        104 - (easedCollapseProgress * 60)
    }
    
    private var profileImageCornerRadius: CGFloat {
        16 - (easedCollapseProgress * 6)
    }
    
    var body: some View {
        ZStack(alignment: .top) {
            ScrollViewWithOnScrollChanged {
                Color.clear.frame(height: maxHeaderHeight)
                
                LazyVStack {
                    profileItems
                    appSettings
                    policies
                    Text("v0.1.0")
                        .padding(.vertical)
                        .font(.rubik(.caption))
                    logoutButton

                }
            } onScrollChanged: { origin in
                scrollOffset = max(-origin.y, 0)
            }
            .scrollIndicators(.hidden)
            
            header
        }
        .ignoresSafeArea(.container, edges: .bottom)
        .mask {
            GeometryReader { geo in
                Rectangle()
                    .frame(
                        width: geo.size.width,
                        height: geo.size.height + geo.safeAreaInsets.bottom
                    )
            }
        }
        .safeAreaInset(edge: .bottom) {
            Color.clear.frame(height: 0)
        }
    }
    
    var border: some View {
        Divider()
            .padding(.horizontal, 8)
    }
    
    var header: some View {
        ZStack(alignment: .top) {
            HStack {
                VStack {
                    Button {
                        print("open edit sheet")
                    } label: {
                        Image(systemName: "pencil")
                            .font(.title)
                            .padding(8)
                    }
                    .buttonStyle(.plain)
                }
                .background(.foreground.opacity(cardOpacity))
                .clipShape(RoundedRectangle(cornerRadius: 16))
                
                Spacer()
                
                HStack {
                    Button {
                        print("open messages sheet")
                    } label: {
                        Image(systemName: "paperplane.fill")
                            .font(.largeTitle)
                            .overlay(alignment: .topTrailing) {
                                VStack {
                                    Text("23")
                                        .font(.rubikMedium(9))
                                        .foregroundStyle(.white)
                                        .bold()
                                }
                                .frame(width: 16, height: 16)
                                .background(.accent)
                                .clipShape(Circle())
                            }
                    }
                    .buttonStyle(.plain)
                    
                    VStack {
                        Button {
                            print("open settings sheet")
                        } label: {
                            Image(systemName: "gear")
                                .font(.title)
                                .padding(8)
                        }
                        .buttonStyle(.plain)
                    }
                    .background(.foreground.opacity(cardOpacity))
                    .clipShape(RoundedRectangle(cornerRadius: 16))
                }
            }
            
            Image("nft")
                .resizable()
                .scaledToFill()
                .frame(width: profileImageWidth, height: profileImageHeight)
                .clipShape(RoundedRectangle(cornerRadius: profileImageCornerRadius - 2))
                .padding(4)
                .overlay {
                    RoundedRectangle(cornerRadius: profileImageCornerRadius)
                        .stroke(.secondary, lineWidth: 2)
                }
        }
        .padding(.horizontal, Layout.screenPadding)
        .padding(.vertical, 8)
        .frame(height: headerHeight, alignment: .top)
        .frame(maxWidth: .infinity)
        .background(Color(.systemBackground))
        .clipped()
        .animation(.easeOut(duration: 0.16), value: easedCollapseProgress)
    }
    
    var profileItems: some View {
        VStack {
            Text("@sylusabel")
                .font(.rubik(.headline))
            Text("Collector since December 2026")
                .font(.rubik(.subheadline))
                .foregroundStyle(.gray.opacity(0.95))
            
            HStack {
                HStack(spacing: 10) {
                    Image(systemName: "rectangle.badge.sparkles.fill")
                        .font(.largeTitle)
                        .foregroundStyle(.gray.opacity(0.5))
                    VStack(alignment: .leading) {
                        Text("1.7k Items")
                            .font(.rubik(.headline))
                        Text("Collected")
                            .font(.rubik(.title3))
                            .foregroundStyle(.gray.opacity(0.9))
                    }
                }
                border
                HStack(spacing: 10) {
                    Image(systemName: "wand.and.sparkles.inverse")
                        .font(.title)
                        .foregroundStyle(.accent)
                    VStack(alignment: .leading) {
                        Text("1k Items")
                            .font(.rubik(.headline))
                        Text("Created")
                            .font(.rubik(.title3))
                            .foregroundStyle(.gray.opacity(0.9))
                    }
                }
            }
            .padding(.vertical)
        
                Button {
                    print("share profile")
                } label: {
                    Image(systemName: "square.and.arrow.up.fill")
                        .font(.title3)
                    Text("Share Profile")
                        .font(.rubik(.headline))
                }
                .frame(height: 44)
                .padding(.horizontal, 44)
                .foregroundStyle(.background)
                .background(Color.primary)
                .clipShape(RoundedRectangle(cornerRadius: 16))
            
            ZStack(alignment: .bottomLeading) {
                Image("card")
                    .resizable()
                    .scaledToFill()
                    .padding(.top)
                
                VStack(alignment: .leading) {
                    HStack(spacing: 2) {
                        Text("0x34...0ea4")
                            .font(.rubik(.subheadline))
                            .foregroundStyle(.white)
                        Button {
                            print("address copied")
                        } label: {
                            Image("copy-icon")
                                .resizable()
                                .frame(width: 14, height: 14)
                                .foregroundStyle(.white)
                        }

                    }
                    Text("0.345 ETH")
                        .font(.rubik(.title3))
                        .foregroundStyle(.white.opacity(0.7))
                }
                .padding()
            }
        }
        .padding(.horizontal, Layout.horizontalItemSpacing)
    }
    
    var appSettings: some View {
        VStack(spacing: 0) {
            HStack {
                HStack {
                    Image(systemName: "translate")
                    Text("Language")
                        .font(.rubik(.body))
                }
                Spacer()
                Text("English")
                    .font(.rubik(.subheadline))
                   
            }
            .padding()
            border
            HStack {
                HStack {
                    Image(systemName: "moon.stars.fill")
                }
                Spacer()
                Toggle("Dark Mode", isOn: $isDarkMode)
                    .font(.rubik(.body))
            }
            .padding()
            border
            HStack {
                HStack {
                    Image(systemName: "faceid")
                }
                Spacer()
                Toggle("Enable Biometrics", isOn: $isBiometrics)
                    .font(.rubik(.body))
            }
            .padding()
            border
            HStack {
                HStack {
                    Image(systemName: "ellipsis.message.fill")
                    Text("Feedback")
                        .font(.rubik(.body))
                }
                Spacer()
                Image(systemName: "chevron.forward")
            }
            .padding()
        }
        .background(.foreground.opacity(cardOpacity))
        .clipShape(RoundedRectangle(cornerRadius: 16))
        .padding(.top)
        .padding(.horizontal, Layout.horizontalItemSpacing)
    }
    
    var policies: some View {
        VStack(spacing: 0) {
            HStack {
                HStack {
                    Image(systemName: "pencil.and.list.clipboard")
                    Text("Terms of Service")
                        .font(.rubik(.body))
                }
                Spacer()
                Image(systemName: "chevron.forward")
            }
            .padding()
            border
            HStack {
                HStack {
                    Image(systemName: "scroll.fill")
                    Text("Privacy Policy")
                        .font(.rubik(.body))
                }
                Spacer()
                Image(systemName: "chevron.forward")
            }
            .padding()
            border
            HStack {
                HStack {
                    Image(systemName: "globe.fill")
                    Text("Socials")
                        .font(.rubik(.body))
                }
                Spacer()
                Image(systemName: "chevron.forward")
            }
            .padding()
        }
        .background(.foreground.opacity(cardOpacity))
        .clipShape(RoundedRectangle(cornerRadius: 16))
        .padding(.top)
        .padding(.horizontal, Layout.horizontalItemSpacing)
    }
    
    var logoutButton: some View {
        Button {
            print("logging out")
        } label: {
            Image(systemName: "power")
            Text("Logout of Loyals")
                .font(.rubik(.body))
        }
        .frame(height: 44)
        .padding(.horizontal, 44)
        .foregroundStyle(.background)
        .background(Color.primary)
        .clipShape(RoundedRectangle(cornerRadius: 16))
        .padding(.top, 16)
        .padding(.horizontal)
        .padding(.bottom, Layout.bottomPadding)
    }
}

#Preview {
    ProfileView()
}
