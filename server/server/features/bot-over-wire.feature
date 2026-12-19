Feature: A bot player acts over the WebSocket
  Scenario: EndTurn passes the turn to player 2 over the wire
    Given a live match with a 60-second per-turn timer
    When player 1 ends their turn
    Then player 2 becomes the current player

  Scenario: The bot plays right after the human ends their turn
    Given a live bot match with a 60-second per-turn timer
    When player 1 ends their turn
    Then player 1 becomes the current player
    And player 2's hero has moved off (15,15)
    And the snapshot carries no running battle

  Scenario: A second client cannot take the bot's seat
    Given a live bot match with a 60-second per-turn timer
    When another client tries to join
    Then the join is rejected
