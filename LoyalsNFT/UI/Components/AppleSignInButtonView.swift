//
//  AppleSignInButtonView.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 14/06/2026.
//

import SwiftUI
internal import AuthenticationServices

struct AppleSignInButtonView: UIViewRepresentable {
    let type: ASAuthorizationAppleIDButton.ButtonType
    let style: ASAuthorizationAppleIDButton.Style

    init(
        type: ASAuthorizationAppleIDButton.ButtonType = .continue,
        style: ASAuthorizationAppleIDButton.Style = .black
    ) {
        self.type = type
        self.style = style
    }

    func makeUIView(context: Context) -> ASAuthorizationAppleIDButton {
        ASAuthorizationAppleIDButton(
            authorizationButtonType: type,
            authorizationButtonStyle: style
        )
    }

    func updateUIView(
        _ uiView: ASAuthorizationAppleIDButton,
        context: Context
    ) {}
}

struct GrowButtonStyle: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .scaleEffect(configuration.isPressed ? 0.95 : 1)
            .opacity(configuration.isPressed ? 0.9 : 1)
            .animation(.easeOut(duration: 0.15), value: configuration.isPressed)
    }
}

#Preview {
    AppleSignInButtonView()
}
