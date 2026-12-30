Feature: Artefacts on the map (M18-T1)
  The map pays in resources and nothing else, so the hero's build stops at what
  a level-up hands out. An artefact is the item the map can pay: it lies on a
  tile, the walk takes it the way it takes a pile (and keeps going), the bag has
  a size, and the seat that has SEEN it remembers it. In this slice the item is
  INERT - the next one gives each kind a lever.

  Scenario: Walking over an artefact puts it in the inventory
    Given a 36x36 square-tile map
    Given an artefact "swift boots" on (1,1)
    Given hero "Ash" of player 1 at (0,1) with 1560 movement points
    When "Ash" moves to (1,1)
    Then "Ash" carries "swift boots"
    And the artefact at (1,1) is gone

  Scenario: A pick-up does not interrupt the walk
    Given a 36x36 square-tile map
    Given an artefact "swift boots" on (1,1)
    Given hero "Ash" of player 1 at (0,1) with 1560 movement points
    When "Ash" moves to (2,1)
    Then "Ash" is at (2,1)
    And "Ash" carries "swift boots"

  Scenario: A full bag leaves the artefact where it lies
    Given a 36x36 square-tile map
    Given hero "Ash" of player 1 carrying 6 artefacts
    Given an artefact "charged cell" on (1,1)
    Given hero "Ash" of player 1 at (0,1) with 1560 movement points
    When "Ash" moves to (1,1)
    Then "Ash" carries 6 artefacts
    And the artefact at (1,1) stands there

  Scenario: The view remembers an artefact once seen and withholds the unseen
    Given a 36x36 square-tile map
    Given an artefact "swift boots" on (2,2)
    Given an artefact "oiled blade" on (20,20)
    When the view for player 1 is built
    Then the view sends an artefact on (2,2)
    And the view sends no artefact on (20,20)

  Scenario: The other seat never sees what this hero carries
    Given a 36x36 square-tile map
    Given hero "Ash" of player 1 carries "swift boots"
    Given hero "Ash" of player 1 at (14,15) with 1560 movement points
    When the view for player 2 is built
    Then player 1's hero carries no artefacts in the view
