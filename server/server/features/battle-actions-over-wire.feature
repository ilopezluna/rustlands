Feature: The five manual battle actions over the WebSocket
  Every scenario walks onto the seeded 4-raider neutral and follows the
  engine's frozen choreography: the acting front and positions below are the
  broadcast truth, probed probe by probe (round 1: riflemen front; the raiders
  approach under the server's auto-play).

  Scenario: BattleMove moves the acting stack
    Given a live match with a 60-second per-turn timer
    When player 1 walks onto the seeded neutral at (5,2)
    When player 1 battle-moves to (1,4)
    Then the stack that acted stands at (1,4)
    And the acting stack is "archers"

  Scenario: BattleShoot fires from range
    Given a live match with a 60-second per-turn timer
    When player 1 walks onto the seeded neutral at (5,2)
    When player 1 battle-moves to (1,4)
    When player 1 battle-shoots at (10,5)
    Then the battle shows round 2
    And the battle view shows "4 raiders" standing at (10,5)
    And the raiders at (10,5) are on 32 hp

  Scenario: BattleWait requeues the acting stack
    Given a live match with a 60-second per-turn timer
    When player 1 walks onto the seeded neutral at (5,2)
    When player 1 battle-moves to (1,4)
    When player 1 battle-waits
    Then the acting stack is "archers"
    And the battle shows round 1

  Scenario: BattleDefend pins the front stack
    Given a live match with a 60-second per-turn timer
    When player 1 walks onto the seeded neutral at (5,2)
    When player 1 battle-moves to (1,4)
    When player 1 battle-shoots at (10,5)
    When player 1 battle-defends
    Then the stack that acted carries the defend flag
    And the acting stack is "archers"

  Scenario: BattleStrike lands when adjacent and settles the battle
    Given a live match with a 60-second per-turn timer
    When player 1 walks onto the seeded neutral at (5,2)
    When player 1 battle-moves to (1,4)
    When player 1 battle-shoots at (10,5)
    When player 1 battle-defends
    When player 1 battle-defends
    When player 1 battle-defends
    When player 1 battle-defends
    When player 1 battle-defends
    When player 1 battle-defends
    When player 1 battle-strikes at (0,4)
    Then the snapshot carries no running battle
    And player 1's hero is still at (5,2)
    And player 1's hero is on 4 XP
