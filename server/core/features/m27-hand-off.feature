Feature: Heroes hand off (M27-T2)
  Two heroes of the same seat, standing on one tile, trade a stack — the army
  grows without the main hero walking home.

  Scenario: Two heroes on one tile trade a stack
    Given a 36x36 square-tile map
    And player 1 has 5000 scrap and 5000 cells
    And player 1 fields a second hero at (0,0) with 1500 movement points
    And hero "Ash" of player 1 at (0,0) with 1500 movement points
    When "Ash" hands 4 riflemen to "Cinder"
    # A hired hero arrives with the starter 10, so the merge reads 14.
    Then the army of "Cinder" reads "14 riflemen"
    And the army of "Ash" reads "6 riflemen"

  Scenario: Heroes apart cannot trade
    Given a 36x36 square-tile map
    And player 1 has 5000 scrap and 5000 cells
    And player 1 fields a second hero at (2,2) with 1500 movement points
    And hero "Ash" of player 1 at (0,0) with 1500 movement points
    When player 1 tries to hand 1 riflemen from "Ash" to "Cinder"
    Then the hand-off is rejected with NotTogether

  Scenario: A hero cannot hand off what it does not hold
    Given a 36x36 square-tile map
    And player 1 has 5000 scrap and 5000 cells
    And player 1 fields a second hero at (0,0) with 1500 movement points
    And hero "Ash" of player 1 at (0,0) with 1500 movement points
    When player 1 tries to hand 4 archers from "Ash" to "Cinder"
    Then the hand-off is rejected with NotAvailable
