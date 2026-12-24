Feature: The end of the match
  GameOver, the frozen aftermath wording, and what a dead match refuses.
  Since M15-T3 a seat is out only with no hero AND no town: losing your hero
  while you still hold a town just costs you the hero.

  Scenario: Killing the last hero of a landless seat ends the match
    Given a 36x36 square-tile map
    And player 2 has no town
    When the aftermath slays player 2's hero
    Then the match is over with player 1 the winner
    When "Ash" moves to (1,0)
    Then the move is rejected with GameOver

  Scenario: Elimination clears the board position
    Given a 36x36 square-tile map
    And player 2 has no town
    When the aftermath slays player 2's hero
    Then player 2 is eliminated

  Scenario: A seat that still owns a town survives its hero
    Given a 36x36 square-tile map
    When the aftermath slays player 2's hero
    Then player 2 is alive

  Scenario: The town hires the replacement
    Given a 36x36 square-tile map
    When the aftermath slays player 1's hero
    And player 1 hires a hero
    Then player 1 is alive
    And "Ash" is at (0,0)

  Scenario: Hiring costs cells and scrap
    Given a 36x36 square-tile map
    And player 1 has 500 scrap and 400 cells
    When the aftermath slays player 1's hero
    And player 1 hires a hero
    Then player 1 has 400 scrap and 340 cells

  Scenario: A seat with a hero cannot hire another
    Given a 36x36 square-tile map
    When player 1 tries to hire a hero
    Then the hire is rejected with HasHero

  Scenario: A landless seat has nowhere to hire
    Given a 36x36 square-tile map
    And player 1 has no town
    When the aftermath slays player 1's hero
    Then player 1 is eliminated
