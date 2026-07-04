//
//  ScannerView.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 25/06/2026.
//

import SwiftUI
import AVKit
import SwiftfulRouting

struct ScannerView: View {
    @Environment(\.openURL) private var openURL
    @Environment(\.router) var router
    
    @State private var isScanning: Bool = false
    @State private var session: AVCaptureSession = .init()
    @State private var qrOutput: AVCaptureMetadataOutput = .init()
    @State private var cameraPermission: CameraPersmission = .idle
    
    @State private var errorMesaage: String = ""
    @State private var showError: Bool = false
    
    @State private var scannedQQRCode: String = ""
    
    @State private var qrDelegate = QRScannerDelegate()
    
    var body: some View {
        VStack {
            Text("Place the QR code inside the square")
                .font(.rubik(.title3))
            Text("Scanning will begin automatically")
                .font(.rubik(.callout))
                .foregroundStyle(.gray.opacity(0.9))
            
            Spacer(minLength: 0)
            
            /// Scanner
            GeometryReader {
                let size = $0.size
                
                ZStack {
                    CameraView(frameSize: CGSize(width: size.width, height: size.width), session: $session)
                        .scaleEffect(0.97)
                    
                    ForEach(0..<4, id: \.self) { index in
                        let rotation = Double(index) * 90
                        
                        RoundedRectangle(cornerRadius: 8, style: .circular)
                            .trim(from: 0.61, to: 0.64)
                            .stroke(.accent, style: StrokeStyle(lineWidth: 5, lineCap: .round, lineJoin: .round))
                            .rotationEffect(.init(degrees: rotation))
                    }
                }
                .frame(width: size.width, height: size.width)
                .overlay(
                    alignment: .top,
                    content: {
                        RoundedRectangle(
                            cornerRadius: 8
                        )
                        .fill(
                            Color.accentColor
                        )
                        .frame(
                            height: 2.5
                        )
                        .shadow(
                            color: .black.opacity(
                                0.8
                            ),
                            radius: 8,
                            x: 0,
                            y: isScanning ? 15 : -15
                        )
                        .offset(
                            y: isScanning ? size.width : 0
                        )
                    
                })
                .frame(maxWidth: .infinity, maxHeight: .infinity)
            }
            .padding(.horizontal, 45)
            
            Spacer(minLength: 15)
            
            Button {
                if !session.isRunning && cameraPermission == .approved {
                    restartCamera()
                    activateScannerAnimation()
                }
            } label: {
                Image(systemName: "qrcode.viewfinder")
                    .font(.title3)
                    .foregroundStyle(.gray)
            }
            
            Spacer(minLength: 45)
        }
        .padding(16)
        .onAppear(perform: cameraPersmission)
        .onDisappear {
            session.stopRunning()
            qrDelegate.scannedCode = nil
        }
        .alert(errorMesaage, isPresented: $showError) {
            if cameraPermission == .denied {
                Button("Settings") {
                    let settingsString = UIApplication.openSettingsURLString
                    if let settingsURL = URL(string: settingsString) {
                        openURL(settingsURL)
                    }
                }
                
                Button("Cancel", role: .cancel) {
                }
            }
        }
        .onChange(of: qrDelegate.scannedCode) { _, newValue in
            if let code = newValue {
                scannedQQRCode = code
                session.stopRunning()
                deactivateScannerAnimation()
                qrDelegate.scannedCode = nil
                
                if checkIfScannedCodeIsAddress(scannedQQRCode) {
                    router.showScreen(.push) { _ in
                        ConfirmSendAddress(address: scannedQQRCode)
                    }
                } else {
                    router.showModal {
                        ModalDetailView(scannedLink: scannedQQRCode)
                            .padding(.horizontal, 45)
                    }
                }
            }
        }
        
    }
    
    private func activateScannerAnimation() {
        withAnimation(
            .easeInOut(
                duration: 0.85
            ).delay(
                0.1
            ).repeatForever(
                autoreverses: true
            )
        ) {
            isScanning = true
        }

    }
    
    private func deactivateScannerAnimation() {
        withAnimation(
            .easeInOut(
                duration: 0.85
            )){
            isScanning = false
        }

    }
    
    private func cameraPersmission() {
        Task {
            switch AVCaptureDevice.authorizationStatus(for: .video) {
            case .authorized:
                cameraPermission = .approved
                if session.inputs.isEmpty {
                    setUpCamera()
                } else {
                    restartCamera()
                }
            case .notDetermined:
                if await AVCaptureDevice.requestAccess(for: .video) {
                    cameraPermission = .approved
                } else {
                    cameraPermission = .denied
                    presentErrorMessage("Please provide access to camera to scan QR code.")
                }
            case .denied, .restricted:
                cameraPermission = .denied
                presentErrorMessage("Please provide access to camera to scan QR code.")
            default: break
            }
        }
    }
    
    func presentErrorMessage(_ message: String) {
        errorMesaage = message
        showError.toggle()
    }
    
    private func setUpCamera() {
        do {
            guard let device = AVCaptureDevice.DiscoverySession(deviceTypes: [.builtInUltraWideCamera, .builtInWideAngleCamera], mediaType: .video, position: .back).devices.first else {
                presentErrorMessage("Something went wrong. Please try opening the app again.")
                return
            }
            
            let input = try AVCaptureDeviceInput(device: device)
            
            guard session.canAddInput(input), session.canAddOutput(qrOutput) else {
                presentErrorMessage("Something went wrong. Please try opening the app again.")
                return
            }
            
            session.beginConfiguration()
            session.addInput(input)
            session.addOutput(qrOutput)
            
            qrOutput.metadataObjectTypes = [.qr]
            qrOutput.setMetadataObjectsDelegate(qrDelegate, queue: .main)
            session.commitConfiguration()
            
            DispatchQueue.global(qos: .background) .async {
                session.startRunning()
            }
            activateScannerAnimation()
        } catch {
            presentErrorMessage(error.localizedDescription)
        }
    }
    
    private func restartCamera() {
        DispatchQueue.global(qos: .background).async {
            session.startRunning()
        }
    }
    
    private func checkIfScannedCodeIsAddress(_ scannedQRCode: String) -> Bool {
        return scannedQRCode.starts(with: "0x")
    }
}

#Preview {
    ScannerView()
}
