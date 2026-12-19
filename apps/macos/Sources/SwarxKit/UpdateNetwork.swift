import Foundation

public protocol UpdateNetwork: Sendable {
    func text(from url: URL) async throws -> String
    func file(from url: URL) async throws -> URL
}
