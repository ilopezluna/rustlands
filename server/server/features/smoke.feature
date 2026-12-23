Feature: Server smoke
  Scenario: WebSocket hello
    Given a running server
    When a client sends a ping over WebSocket
    Then the client receives a pong

  Scenario: A standard match seeds terrain variety (issue #64)
    Given a live match with a 60-second per-turn timer
    Then the view reports a 36x36 map
    And the view's terrain string encodes 8 rough and 5 blocked tiles

