Feature: Server timers and matches
  Scenario: A move arriving after the deadline advances the turn and is rejected
    Given a running server without the sweeper
    And a live match with a 1-second per-turn timer
    And the turn deadline has passed
    When player 1 moves onto (0,1)
    Then player 2 becomes the current player
    And the move is rejected
    And player 1's hero is still at (0,0)

  Scenario: The background sweeper advances a missed deadline on its own
    Given a running server
    And a live match with a 1-second per-turn timer
    When no player acts before the deadline
    Then player 2 becomes the current player
