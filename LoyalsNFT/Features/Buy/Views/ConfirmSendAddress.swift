//
//  ConfirmSendAddress.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 25/06/2026.
//

import SwiftUI

struct ConfirmSendAddress: View {
    var address: String = "0xf4e...bcd"
    var body: some View {
        Text("Confirm Send Address")
        Text(address)
            .font(.rubik(.title2))
    }
}

#Preview {
    ConfirmSendAddress()
}
