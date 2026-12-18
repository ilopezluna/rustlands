Feature: Server smoke
  Scenario: WebSocket hello
    Given a running server
    When a client sends a ping over WebSocket
    Then the client receives a pong
