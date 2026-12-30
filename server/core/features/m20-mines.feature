Feature: The mines pay their owner (M20-T1)
  A mine is taken by the step that lands on it and pays its owner every day.
  Stealing one from the enemy seat moves the income with it.

  Scenario: An unowned mine becomes yours when you step on it
    Given a 36x36 square-tile map
    And a scrap mine of 2 stands at (3,3)
    And hero "Ash" of player 1 at (1,3) with 1000 movement points
    When "Ash" moves onto (3,3)
    Then the mine at (3,3) belongs to player 1

  Scenario: A mine pays every day
    Given a 36x36 square-tile map
    And a scrap mine of 2 belongs to player 1
    And player 1 has 0 scrap and 0 cells
    When both players end their turns
    # The village hall already pays 100 cells a day; the mine adds the scrap.
    Then player 1 has 2 scrap and 100 cells

  Scenario: A cells mine pays in cells
    Given a 36x36 square-tile map
    And a cells mine of 100 belongs to player 1
    And player 1 has 0 scrap and 0 cells
    When both players end their turns
    Then player 1 has 0 scrap and 200 cells

  Scenario: Taking an enemy mine steals its income
    Given a 36x36 square-tile map
    And a scrap mine of 2 belongs to player 2
    And hero "Ash" of player 1 at (2,3) with 1000 movement points
    When "Ash" moves onto (3,3)
    Then the mine at (3,3) belongs to player 1
    And player 2's mine income of scrap reads 0

  Scenario: A guarded mine is a battle first
    Given a 36x36 square-tile map
    And a scrap mine of 2 stands at (3,3)
    And a neutral stack of 5 raiders on (3,3)
    And hero "Ash" of player 1 at (1,3) with 1000 movement points
    When "Ash" moves onto (3,3)
    Then an encounter is pending at (3,3)
    And the mine at (3,3) belongs to nobody

  Scenario: A mine already yours does not change hands
    Given a 36x36 square-tile map
    And a scrap mine of 2 belongs to player 1
    And hero "Ash" of player 1 at (2,3) with 1000 movement points
    When "Ash" moves onto (3,3)
    Then the mine at (3,3) belongs to player 1
    And player 1's mine income of scrap reads 2

  Scenario: The view carries the mines this seat has seen
    Given a 36x36 square-tile map
    And a scrap mine of 2 stands at (1,1)
    And a cells mine of 100 stands at (20,20)
    When the view for player 1 is built
    Then the view lists the mine at (1,1) and not the one at (20,20)
