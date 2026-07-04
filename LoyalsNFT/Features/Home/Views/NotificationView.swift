//
//  NotificationView.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 30/06/2026.
//

import SwiftUI

struct NotificationView: View {
    let notifications: [String]
    
    var body: some View {
        VStack {
            HStack {
                Text("Your Notifications")
                    .font(.rubik(.title2))
                Spacer()
                if !notifications.isEmpty {
                    Button {
                        print("all as read")
                    } label: {
                        Image(systemName: "checkmark.circle.dotted")
                        Text("Mark all as read")
                            .font(.rubik(.subheadline))
                    }
                }
            }
            ScrollView {
                if notifications.isEmpty {
                    EmptyView(message: "It's all quiet for now.")
                } else {
                    LazyVStack {
                        ForEach(notifications, id: \.self) { notification in
                            notificationItem(notification)
                        }
                    }
                }
            }
        }
        .padding(.horizontal, Layout.horizontalItemSpacing)
        .padding(.top, 44)
    }
    
    private func notificationItem(_ notification: String) -> some View {
        HStack {
            Image("avax")
                .resizable()
                .frame(width: 44, height: 44)
                .scaledToFill()
                .clipShape(Circle())
            HStack {
                VStack {
                    Text(notification)
                        .font(.rubik(.headline))
                    Text(notification)
                        .font(.rubik(.caption))
                }
                Spacer()
                VStack(alignment: .trailing) {
                    Image(systemName: "circle.fill")
                        .foregroundStyle(.accent)
                        .font(.caption)
                    Text("2h ago")
                        .font(.rubik(.caption))
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        }
        .frame(maxWidth: .infinity)
        .padding(.vertical, 6)
    }
}

#Preview {
    NotificationView(notifications: [])
}
