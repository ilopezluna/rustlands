Feature: The chests ask a question (M20-T2)
  A chest stops the walk where it lies and waits for the seat to choose: the
  scrap or the experience. The reward lands on the pick, never on arrival.

  Scenario: A chest stops the walk and offers a choice
    Given a 36x36 square-tile map
    And a chest of 500 scrap or 300 xp stands at (3,3)
    And hero "Ash" of player 1 at (1,3) with 1000 movement points
    When "Ash" moves onto (3,3)
    Then a chest is pending for player 1
    And player 1 has 500 scrap and 400 cells
    And "Ash" is at (3,3)

  Scenario: The first pick is the scrap
    Given a 36x36 square-tile map
    And a chest of 500 scrap or 300 xp stands at (3,3)
    And hero "Ash" of player 1 at (1,3) with 1000 movement points
    And "Ash" has found the chest at (3,3)
    When player 1 picks the chest's option 0
    Then player 1 has 1000 scrap and 400 cells
    And no chest is pending for player 1

  Scenario: The second pick is the experience, and a big jump offers a level-up
    Given a 36x36 square-tile map
    And a chest of 500 scrap or 300 xp stands at (3,3)
    And hero "Ash" of player 1 at (1,3) with 1000 movement points
    And "Ash" has found the chest at (3,3)
    When player 1 picks the chest's option 1
    Then "Ash" is on 300 XP
    And "Ash" has a pending level-up with 2 options
    And player 1 has 500 scrap and 400 cells

  Scenario: A pick with no chest waiting is refused
    Given a 36x36 square-tile map
    When player 1 picks the chest's option 0
    Then the chest pick is rejected with NoPendingChest

  Scenario: A bad pick is refused
    Given a 36x36 square-tile map
    And a chest of 500 scrap or 300 xp stands at (3,3)
    And hero "Ash" of player 1 at (1,3) with 1000 movement points
    And "Ash" has found the chest at (3,3)
    When player 1 picks the chest's option 7
    Then the chest pick is rejected with BadPick
    And a chest is pending for player 1

  Scenario: A chest the seat has already answered is gone
    Given a 36x36 square-tile map
    And a chest of 500 scrap or 300 xp stands at (3,3)
    And hero "Ash" of player 1 at (1,3) with 1000 movement points
    And "Ash" has found the chest at (3,3)
    When player 1 picks the chest's option 0
    Then player 1 has 1000 scrap and 400 cells
    And no chest is pending for player 1
