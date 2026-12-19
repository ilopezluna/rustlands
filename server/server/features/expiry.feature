Feature: Server timers and matches
  Scenario: A deadline past its time advances the turn on the next intent
    Given a live match with a 1-second per-turn timer
    When the turn deadline passes without intents
    Then player 2 becomes the current player
