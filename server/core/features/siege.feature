Feature: A town can be taken
  The enemy town stopped being terrain in M15-T1: a garrisoned one is a siege
  the transport turns into a battle (covered over the wire), an undefended one
  falls on arrival, and the town changes hands keeping everything built in it.
  `towns.feature` covers the besieged case at the core level.

  Scenario: An undefended town is captured on arrival
    Given a 36x36 square-tile map
    And hero "Ash" at (14,15) with 1000 movement points
    When "Ash" moves onto (15,15)
    Then a town capture is reported
    And the town at (15,15) belongs to player 1
    And "Ash" is at (15,15)

  Scenario: A captured town keeps what it built and what it stocked
    Given a 36x36 square-tile map
    And hero "Ash" at (14,15) with 1000 movement points
    And player 2's town already has the buildings "village_hall, barracks"
    And the town of player 2 has 7 raiders available
    When "Ash" moves onto (15,15)
    Then the town at (15,15) belongs to player 1
    And the town at (15,15) lists "village_hall, barracks"
    And the town at (15,15) has 7 raiders available

  Scenario: A captured town pays its new owner
    Given a 36x36 square-tile map
    And hero "Ash" at (14,15) with 1000 movement points
    And player 2's town already has the buildings "village_hall, barracks"
    When "Ash" moves onto (15,15)
    And both players end their turns
    Then the town at (15,15) belongs to player 1
    And player 1 has 600 cells
