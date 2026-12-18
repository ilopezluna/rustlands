Feature: Server timers and matches
  Scenario: Timer expiry ends the turn
    Given a live match with a 2-second per-turn timer
    When the timer for player 1 expires
    Then no more move intents from player 1 are accepted
    And player 2 becomes the current player
