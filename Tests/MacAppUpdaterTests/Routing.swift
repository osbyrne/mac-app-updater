import XCTest
import MacAppUpdater

final class Routing: XCTestCase {
    func testUpdateStatusChannelsStaySeparate() throws {
        func action(_ json: String) throws -> UpdateStatus.Action? {
            try JSONDecoder().decode(UpdateStatus.self, from: Data(json.utf8)).action
        }
        XCTAssertEqual(try action(#"{"channel":"github","current":"1.0.0","available":"1.1.0"}"#),
                       .restart("1.1.0"))
        XCTAssertNil(try action(#"{"channel":"github","current":"1.0.0","available":null}"#))
        XCTAssertEqual(try action(#"{"channel":"nix","current":"1.0.0","managed":true,"input":"store"}"#),
                       .updateInput("store"))
        XCTAssertNil(try action(#"{"channel":"nix","current":"1.0.0","managed":false,"input":"store","available":"1.1.0"}"#))
        XCTAssertThrowsError(try action(#"{"channel":"unknown","current":"1.0.0"}"#))
    }
}
