//
//  QRScannerDelegate.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 25/06/2026.
//

import SwiftUI
import AVKit

@Observable
final class QRScannerDelegate: NSObject, AVCaptureMetadataOutputObjectsDelegate {
    var scannedCode: String?
    func metadataOutput(_ output: AVCaptureMetadataOutput, didOutput metadataObjects: [AVMetadataObject], from connection: AVCaptureConnection) {
        if let metadataObject = metadataObjects.first {
            guard let readableObject = metadataObject as? AVMetadataMachineReadableCodeObject else { return }
            guard let readableCode =  readableObject.stringValue else { return }
            scannedCode = readableCode
            print(readableCode)
        }
    }
}

