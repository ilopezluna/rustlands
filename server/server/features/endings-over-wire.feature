Feature: PvP and the end of the match over the WebSocket
  The choreography is frozen: the bot's first day (its own allowance, archers
  setting the pace) ends on the (4,10) scrap pile, and the human hunting it down
  on its own first turn opens the hero-vs-hero battle.

  # M22-T1: the dice are in the fight now, and this choreography's duel resolves
  # the other way — the human wins. The re-hire path it used to pin lives in
  # `gameover.feature` (core), where the armies are seeded rather than frozen.
  Scenario: The human hunts the bot down and the bot loses its hero
    Given a live bot match with a 60-second per-turn timer
    When player 1 ends their turn
    When player 1 hunts the enemy hero down at (4,10)
    Then a battle has started
    And the defending side fields an army, not neutrals
    When player 1 quick-resolves the battle
    Then player 2 fields no hero
    And the match is still running

  Scenario: A two-human match turns away a third client
    Given a live match with a 60-second per-turn timer
    When another client tries to join
    Then the join is rejected

  Scenario: An unknown match id turns away a join
    Given a live bot match with a 60-second per-turn timer
    When another client tries to join the match "not-a-match"
    Then the join is rejected

  Scenario: A battle action with no running battle errors
    Given a live match with a 60-second per-turn timer
    When player 1 attempts a battle move
    Then the action is rejected with "not part of this battle"

  Scenario: An out-of-turn move errors with the turn gate
    Given a live match with a 60-second per-turn timer
    When player 1 ends their turn
    When player 1 moves onto (2,0)
    Then the move is rejected

  Scenario: The sweeper still serves the player left after a disconnect
    Given a live match with a 1-second per-turn timer
    When the first player disconnects
    Then the remaining player receives the sweeper's turn advance
