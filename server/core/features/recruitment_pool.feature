Feature: Dwellings stock creatures and the week refills them
  Recruiting is no longer an unlimited shop (M14-T3, issue #101): every town
  holds a pool per kind, a dwelling that completes starts stocked, and the
  first day of each week adds one week of growth on top.

  Scenario: A new town has nothing in stock
    Given a 36x36 square-tile map
    Then the town of player 1 has 0 raiders available

  Scenario Outline: Completing a dwelling stocks one week of growth
    Given a 36x36 square-tile map
    And player 1 has 2000 scrap and 2000 cells and 2000 components
    When player 1 builds the <building>
    And both players end their turns
    Then player 1's town lists "<built>"
    And the town of player 1 has <count> <kind> available

    Examples:
      | building | kind     | count | built                  |
      | barracks | riflemen | 14    | village_hall, barracks |
      | barracks | raiders  | 14    | village_hall, barracks |

  Scenario: A level-2 dwelling stocks one week too
    Given a 36x36 square-tile map
    And player 1's town already has the buildings "village_hall, barracks"
    And player 1 has 2000 scrap and 2000 cells and 2000 components
    When player 1 builds the archery_range
    And both players end their turns
    Then the town of player 1 has 9 archers available

  Scenario: Recruiting spends the pool
    Given a 36x36 square-tile map
    And player 1's town already has the buildings "village_hall, barracks"
    And the town of player 1 has 14 raiders available
    And player 1 has 0 scrap and 500 cells
    When player 1 recruits 2 raiders
    Then the town of player 1 has 12 raiders available
    And player 1's town garrison holds "2 raiders"

  Scenario: A recruit beyond the pool is NotAvailable
    Given a 36x36 square-tile map
    And player 1's town already has the buildings "village_hall, barracks"
    And the town of player 1 has 14 raiders available
    And player 1 has 0 scrap and 500 cells
    When player 1 tries to recruit 15 raiders
    Then the recruit is rejected with NotAvailable
    And the town of player 1 has 14 raiders available

  Scenario: The week refills every built dwelling
    Given a 36x36 square-tile map
    And player 1's town already has the buildings "village_hall, barracks"
    And the town of player 1 has 3 raiders available
    When the day rolls over 7 times
    Then the town of player 1 has 17 raiders available

  Scenario: No growth before the week turns
    Given a 36x36 square-tile map
    And player 1's town already has the buildings "village_hall, barracks"
    And the town of player 1 has 3 raiders available
    When the day rolls over 6 times
    Then the town of player 1 has 3 raiders available
