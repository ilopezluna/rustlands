Feature: The end of the match
  GameOver, the frozen aftermath wording, and what a dead match refuses.

  Scenario: Killing the last hero ends the match
    Given a 16x16 square-tile map
    When the aftermath slays player 2's hero
    Then the match is over with player 1 the winner
    When "Ash" moves to (1,0)
    Then the move is rejected with GameOver

  Scenario: Elimination clears the board position
    Given a 16x16 square-tile map
    When the aftermath slays player 2's hero
    Then player 2 is eliminated