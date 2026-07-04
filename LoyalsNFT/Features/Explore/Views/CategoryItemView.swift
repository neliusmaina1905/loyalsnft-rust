//
//  CategoryItemView.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 21/06/2026.
//

import SwiftUI

struct CategoryItemView: View {
    var name: String = "All"
    var isSelected: Bool = false
    
    var body: some View {
        VStack {
            Text(name.capitalized)
                .font(.rubik(.body))
        }
        .frame(minWidth: 40)
        .padding(.vertical, 8)
        .padding(.horizontal, 16)
        .themeColors(isSelected: isSelected)
        .clipShape(
            RoundedRectangle(
                cornerRadius: 20
            )
        )
        
    }
}

extension View {
    func themeColors(isSelected: Bool) -> some View {
        self
            .background(isSelected ? Color.primary : Color.gray.opacity(0.1))
            .foregroundStyle(isSelected ? Color(.systemBackground) : Color.primary)
    }
}

#Preview {
    CategoryItemView()
    CategoryItemView(name: "Profiles", isSelected: true)
}
