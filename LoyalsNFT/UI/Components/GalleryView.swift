//
//  GalleryView.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 01/07/2026.
//

import SwiftUI
import SwiftfulUI

struct GalleryView<Header: View, CollapsedHeader: View, Content: View>: View {
    private let collapseThreshold: CGFloat
    private let spacing: CGFloat
    private let header: () -> Header
    private let collapsedHeader: (_ isVisible: Bool) -> CollapsedHeader
    private let content: () -> Content
    
    @State private var isCollapsedHeaderVisible: Bool = true
    
    init(
        collapseThreshold: CGFloat = 150,
        spacing: CGFloat = 12,
        @ViewBuilder header: @escaping () -> Header,
        @ViewBuilder collapsedHeader: @escaping (_ isVisible: Bool) -> CollapsedHeader,
        @ViewBuilder content: @escaping () -> Content
    ) {
        self.collapseThreshold = collapseThreshold
        self.spacing = spacing
        self.header = header
        self.collapsedHeader = collapsedHeader
        self.content = content
    }
    
    var body: some View {
        ZStack {
            ScrollView(.vertical) {
                LazyVStack(spacing: spacing) {
                    header()
                        .readingFrame { frame in
                            isCollapsedHeaderVisible = frame.maxY < collapseThreshold
                        }
                    
                    content()
                }
            }
            .scrollIndicators(.hidden)
            
            collapsedHeader(isCollapsedHeaderVisible)
                .foregroundStyle(.foreground)
                .animation(.smooth, value: isCollapsedHeaderVisible)
                .frame(maxHeight: .infinity, alignment: .top)
        }
    }
}

#Preview {
    GalleryView {
        StretchyHeaderView()
    } collapsedHeader: { isVisible in
        Text("Sylus A.")
            .font(.headline)
            .padding(.vertical, 20)
            .frame(maxWidth: .infinity)
            .background(.thinMaterial)
            .opacity(isVisible ? 1 : 0)
    } content: {
        VStack(spacing: 12) {
            ForEach(0..<10) { item in
                Text("Item \(item)")
                    .frame(maxWidth: .infinity)
                    .padding()
                    .background(.foreground.opacity(0.08))
                    .clipShape(RoundedRectangle(cornerRadius: 12))
            }
        }
        .padding()
    }
}
