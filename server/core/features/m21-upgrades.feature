Feature: The ladder upgrades (M21-T1)
  The forge turns a stack into its upgraded kind for a price per creature; the
  hero has to be standing in the town that owns it.

  Scenario: The upgraded kinds are stronger than their originals
    Given a 36x36 square-tile map
    Then the upgrade of riflemen is veterans and it is stronger
    And the upgrade of ghouls is revenants and it is stronger

  Scenario: A forge turns the stack in town
    Given a 36x36 square-tile map
    And player 1 has 2000 scrap and 2000 cells and 2000 components
    And player 1 has built the barracks
    And player 1 has built the forge
    And hero "Ash" of player 1 at (0,0) with 1500 movement points
    When player 1 upgrades 10 riflemen
    Then the army of "Ash" reads "10 veterans"
    # 2000 - 400 (barracks) - 600 (forge) - 400 (the upgrade) = 600 scrap.
    And player 1 has 600 scrap and 2000 cells

  Scenario: No forge, no upgrade
    Given a 36x36 square-tile map
    And player 1 has built the barracks
    And player 1 has 2000 scrap and 2000 cells
    And hero "Ash" of player 1 at (0,0) with 1500 movement points
    When player 1 tries to upgrade 10 riflemen
    Then the upgrade is rejected with NotUnlocked

  Scenario: The forge needs the town
    Given a 36x36 square-tile map
    And player 1 has 2000 scrap and 2000 cells and 2000 components
    And player 1 has built the barracks
    And player 1 has built the forge
    And hero "Ash" of player 1 at (5,5) with 1500 movement points
    When player 1 tries to upgrade 10 riflemen
    Then the upgrade is rejected with NotInTown

  Scenario: A kind the army never had cannot be upgraded
    Given a 36x36 square-tile map
    And player 1 has 2000 scrap and 2000 cells and 2000 components
    And player 1 has built the barracks
    And player 1 has built the forge
    And hero "Ash" of player 1 at (0,0) with 1500 movement points
    When player 1 tries to upgrade 5 ghouls
    Then the upgrade is rejected with NotAvailable

  Scenario: An upgraded kind has no second tier
    Given a 36x36 square-tile map
    When player 1 tries to upgrade 5 veterans
    Then the upgrade is rejected with UnknownUnit
