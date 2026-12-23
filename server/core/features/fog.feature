Feature: Fog of war
  Fog is match state (M13-T3): the server keeps one `seen` bitmap per player and
  withholds what that player has never had in sight. Static objects (piles,
  towns) ship once seen; moving stacks ship only while they stand inside it.

  Scenario: A fresh match sees around its own hero and town
    Given a 36x36 square-tile map
    When the view for player 1 is built
    Then the view marks (0,0) seen
    And the view marks (5,0) seen
    And the view marks (6,0) unseen
    And the view marks (20,20) unseen

  Scenario: Walking north grows the seen area
    Given a 36x36 square-tile map
    When "Ash" moves to (8,0)
    And the view for player 1 is built
    Then the view marks (13,0) seen
    And the view marks (14,0) unseen

  Scenario: A stack outside sight never reaches the payload
    Given a 36x36 square-tile map
    And a neutral stack of 4 raiders on (20,20)
    When the view for player 1 is built
    Then the view sends no neutral stack

  Scenario: The town keeps its own sight, the wilds forget what walks away
    Given a 36x36 square-tile map
    And a neutral stack of 4 raiders on (2,3)
    And a neutral stack of 4 wolves on (16,3)
    When "Ash" moves to (14,0)
    And the view for player 1 is built
    Then the view sends a neutral stack on (2,3)
    And the view sends a neutral stack on (16,3)
    When both players end their turns
    And "Ash" moves to (7,0)
    And the view for player 1 is built
    Then the view sends a neutral stack on (2,3)
    And the view sends no neutral stack on (16,3)

  Scenario: A pile is remembered after its tile leaves sight
    Given a 36x36 square-tile map
    And a scrap pile of 30 on (14,2)
    When "Ash" moves to (14,0)
    And the view for player 1 is built
    Then the view sends the scrap pile of 30 on (14,2)
    When both players end their turns
    And "Ash" moves to (7,0)
    And the view for player 1 is built
    Then the view sends the scrap pile of 30 on (14,2)

  Scenario: The enemy hero is withheld until it stands in sight
    Given a 36x36 square-tile map
    When the view for player 1 is built
    Then player 2's hero is absent from the view
    When "Ash" moves to (11,11)
    And the view for player 1 is built
    Then player 2's hero stands at (15,15) in the view
