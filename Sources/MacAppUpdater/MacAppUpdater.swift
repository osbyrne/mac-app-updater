import Darwin
import Foundation

public struct UpdateStatus: Decodable, Sendable {
    public enum Channel: String, Decodable, Sendable { case github, nix }
    public enum Action: Equatable, Sendable {
        case restart(String)
        case updateInput(String)
    }

    public let channel: Channel
    public let current: String
    private let available: String?
    private let managed: Bool?
    private let input: String?

    public var action: Action? {
        switch channel {
        case .github: return available.map(Action.restart)
        case .nix: return managed == true ? input.map(Action.updateInput) : nil
        }
    }
}

public struct MacAppUpdater: Sendable {
    private let repo: String
    private let pattern: String
    private let flake: String

    public init(repository: String, diskImage: String, flakeDirectory: String? = nil) {
        repo = repository
        pattern = diskImage
        flake = flakeDirectory ?? FileManager.default.homeDirectoryForCurrentUser
            .appendingPathComponent(".config/nix-app-store").path
    }

    /// Synchronous. Call off the main actor and quit the host only after a successful install.
    public func check(approvedVersion: String? = nil) throws -> UpdateStatus {
        var request = ["repo": repo, "pattern": pattern, "flake": flake,
                       "app": Bundle.main.bundlePath, "action": "check"]
        if let version = approvedVersion {
            request["action"] = "install"
            request["version"] = version
        }
        let status = try JSONDecoder().decode(UpdateStatus.self, from: Self.call(request))
        if let version = approvedVersion, status.action != .restart(version) {
            throw Failure(error: "The release changed. Check again.")
        }
        return status
    }

    public static func openStoreUpdates() throws {
        _ = try call(["action": "store"])
    }

    private struct Failure: Decodable, LocalizedError {
        let error: String
        var errorDescription: String? { error }
    }

    // Only load the library sealed inside this app. Never search the user's library path.
    private static func call(_ request: [String: String]) throws -> Data {
        typealias Invoke = @convention(c) (UnsafePointer<UInt8>?, Int, UnsafeMutablePointer<UInt8>?, Int) -> Int
        guard let path = Bundle.main.privateFrameworksURL?.appendingPathComponent("libmac_app_updater.dylib").path,
              let library = dlopen(path, RTLD_NOW | RTLD_LOCAL) else {
            throw Failure(error: "This build cannot load the app updater.")
        }
        defer { dlclose(library) }
        guard let entry = dlsym(library, "mac_app_updater_v1") else {
            throw Failure(error: "Incompatible app updater version.")
        }
        let invoke = unsafeBitCast(entry, to: Invoke.self)
        let input = try JSONEncoder().encode(request)
        var output = Data(count: 65536)
        let count = input.withUnsafeBytes { source in
            output.withUnsafeMutableBytes { destination in
                invoke(source.bindMemory(to: UInt8.self).baseAddress, source.count,
                       destination.bindMemory(to: UInt8.self).baseAddress, destination.count)
            }
        }
        guard count > 0, count <= output.count else { throw Failure(error: "Invalid updater reply.") }
        output.count = count
        if let failure = try? JSONDecoder().decode(Failure.self, from: output) { throw failure }
        return output
    }
}
