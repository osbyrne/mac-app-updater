import CryptoKit
import Foundation

func fail(_ message: String) -> Never {
    FileHandle.standardError.write(Data((message + "\n").utf8))
    exit(1)
}

func sign() throws {
    guard CommandLine.arguments.count == 2 else { fail("Usage: swift sign.swift <release-directory>") }
    guard let encoded = ProcessInfo.processInfo.environment["MAC_APP_UPDATE_KEY"],
          let seed = Data(base64Encoded: encoded), seed.count == 32 else {
        fail("Missing or invalid MAC_APP_UPDATE_KEY")
    }
    let key = try Curve25519.Signing.PrivateKey(rawRepresentation: seed)
    let pinned = try String(contentsOfFile: "update-ed25519.pub", encoding: .utf8)
        .trimmingCharacters(in: .whitespacesAndNewlines)
    guard key.publicKey.rawRepresentation.base64EncodedString() == pinned else {
        fail("Signing key does not match update-ed25519.pub")
    }

    let directory = URL(fileURLWithPath: CommandLine.arguments[1], isDirectory: true)
    let files = try FileManager.default.contentsOfDirectory(at: directory, includingPropertiesForKeys: [.isRegularFileKey])
        .filter { ["zip", "dmg"].contains($0.pathExtension) }
    guard files.contains(where: { $0.pathExtension == "dmg" }) else { fail("No disk image to sign") }
    for file in files {
        guard try file.resourceValues(forKeys: [.isRegularFileKey]).isRegularFile == true else {
            fail("Expected a regular release file")
        }
        let bytes = try Data(contentsOf: file)
        let signature = try key.signature(for: bytes)
        guard key.publicKey.isValidSignature(signature, for: bytes) else { fail("Signature verification failed") }
        try signature.write(to: file.appendingPathExtension("sig"), options: .atomic)
        print("Signed \(file.lastPathComponent)")
    }
}

do { try sign() } catch { fail("Could not sign release files: \(error.localizedDescription)") }
