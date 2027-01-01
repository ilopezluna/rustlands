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

  # M27-T1: a roster means each hero moves on its own...
  Scenario: Each hero moves on its own
    Given a 36x36 square-tile map
    And player 1 has 5000 scrap and 5000 cells
    And player 1 fields a second hero at (1,0) with 1500 movement points
    When "Cinder" moves to (2,0)
    Then "Cinder" is at (2,0)
    And "Ash" is at (0,0)

  # ...and losing one costs a slot, not the seat.
  Scenario: Losing one hero costs a slot
    Given a 36x36 square-tile map
    And player 1 has 5000 scrap and 5000 cells
    And player 1 fields a second hero at (1,0) with 1500 movement points
    When the aftermath slays "Ash"
    Then player 1 is alive
    And player 1 fields 1 heroes

  # M27-T1: a seat fields a roster of three, not one hero.
  Scenario: A full roster cannot hire another
    Given a 36x36 square-tile map
    And player 1 has 5000 scrap and 5000 cells
    # Ash is already on the roster, so two hires fill it.
    When player 1 fills the roster with 2 heroes
    Then player 1 fields 3 heroes
    When player 1 tries to hire a hero
    Then the hire is rejected with HeroCap

  Scenario: A landless seat has nowhere to hire
    Given a 36x36 square-tile map
    And player 1 has no town
    When the aftermath slays player 1's hero
    Then player 1 is eliminated
