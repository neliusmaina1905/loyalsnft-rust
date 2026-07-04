//
//  ModalDetailView.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 25/06/2026.
//

import SwiftUI

struct ModalDetailView: View {
    @Environment(\.dismiss) var dismiss
    
    var scannedLink: String = "no_link_yet"

    var body: some View {
        VStack(spacing: 20) {
            Text("This is a Connect Modal View")
                .font(.rubik(.headline))
                .padding(.top)
            
            Text(scannedLink)
                .font(.rubik(.subheadline))
            Spacer()
            HStack(spacing: 20) {
                Button("Cancel") {
                    dismiss()
                }
                .font(.rubik(.subheadline))
                .frame(height: 35)
                .padding(.horizontal)
                .foregroundStyle(Color(.white))
                .background(.accent)
                .clipShape(RoundedRectangle(cornerRadius: 10))
                
                Spacer()
                
                Button("Connect Loyals") {
                    print("Connection happens here")
                }
                .font(.rubik(.subheadline))
                .frame(height: 35)
                .padding(.horizontal)
                .foregroundStyle(Color(.systemBackground))
                .background(.foreground)
                .clipShape(RoundedRectangle(cornerRadius: 10))
            }
            .padding()
        }
        .frame(maxWidth: .infinity)
        .frame(height: 190)
        .background(
            Color(.systemBackground)
                .cornerRadius(16)
        )
        .overlay {
            RoundedRectangle(cornerRadius: 16)
                .stroke(Color.gray.opacity(0.5), lineWidth: 1)
            
        }
        
    }
}

#Preview {
    ZStack {
        Color.green
            .ignoresSafeArea()
        ModalDetailView()
            .padding(
                .horizontal,
                45
            )
    }
}
