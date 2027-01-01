Feature: The market converts (M26-T1)
  The town's marketplace converts between the three resources at two for one.
  The town must hold the building and the stock must cover the rate.

  Scenario: No marketplace, no trade
    Given a 36x36 square-tile map
    And player 1 has 2000 scrap and 2000 cells
    When player 1 tries to trade 10 cells for scrap
    Then the trade is rejected with NotUnlocked

  Scenario: Two of anything buy one of what you need
    Given a 36x36 square-tile map
    And player 1 has built the marketplace
    And player 1 has 2000 scrap and 2000 cells
    When player 1 trades 100 cells for scrap
    Then player 1 has 2100 scrap and 1800 cells

  Scenario: The stock has to cover the rate
    Given a 36x36 square-tile map
    And player 1 has built the marketplace
    And player 1 has 0 scrap and 50 cells
    When player 1 tries to trade 100 cells for scrap
    Then the trade is rejected with NotEnoughResources

  Scenario: A resource cannot be traded for itself
    Given a 36x36 square-tile map
    And player 1 has built the marketplace
    And player 1 has 2000 scrap and 2000 cells
    When player 1 tries to trade 10 cells for cells
    Then the trade is rejected with SameResource

  Scenario: Components buy cells too
    Given a 36x36 square-tile map
    And player 1 has built the marketplace
    And player 1 has 1000 scrap and 1000 cells and 1000 components
    When player 1 trades 40 components for cells
    Then player 1 has 1000 scrap and 1040 cells and 920 components
