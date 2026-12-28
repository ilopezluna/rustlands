Feature: Secondary skills upgrade the map's levers (M17-T3)
  HoMM3's secondary skills are the upgrades of the four constants the
  adventure map runs on: logistics buys movement points, pathfinding cheapens
  rough ground, scouting widens the hero's sight ring and mysticism hands back
  extra spell points with the day. Each one reaches exactly ONE helper, so the
  spawn seed, the day rollover and both seats' views cannot disagree.

  Scenario: Logistics raises the daily allowance
    Given a 36x36 square-tile map
    Given hero "Ash" of player 1 with 20 riflemen
    Given hero "Ash" of player 1 has logistics rank 3
    When both players end their turns
    Then "Ash" has 2028 movement points left

  Scenario: Pathfinding cheapens rough ground
    Given a 36x36 square-tile map
    Given hero "Ash" of player 1 at (0,1) with 1560 movement points
    Given a rough tile at (1,1)
    Given hero "Ash" of player 1 has pathfinding rank 1
    When "Ash" moves to (1,1)
    # 1560 - 115: rank 1 rough instead of the plain 125.
    Then "Ash" has 1445 movement points left

  Scenario: Scouting widens the hero's ring and only the hero's
    Given a 36x36 square-tile map
    Given hero "Ash" of player 1 at (10,10) with 1560 movement points
    Given hero "Ash" of player 1 has scouting rank 3
    # Sight folds into the remembered bitmap at the day's rollover.
    When both players end their turns
    And the view for player 1 is built
    Then the view marks (18,10) seen
    And the view marks (19,10) unseen
    # The home town keeps its own five tiles whatever the hero learned.
    And the view marks (6,0) unseen

  Scenario: Mysticism credits mana with the day
    Given a 36x36 square-tile map
    Given hero "Ash" of player 1 stands on 1 knowledge
    Given hero "Ash" of player 1 has mysticism rank 2
    When both players end their turns
    Then "Ash" stands on 14 mana
