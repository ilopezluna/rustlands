Feature: PvP and the end of the match over the WebSocket
  The choreography is frozen: the bot takes the (10,13) neutral on turn 1
  (10,10) pile turn 2 and the (5,2) neutral turn 3; the human hunting (5,2)
  on its third turn opens the hero-vs-hero battle.

  Scenario: The human hunts the bot down and loses, ending the match
    Given a live bot match with a 60-second per-turn timer
    When player 1 ends their turn
    And player 1 ends their turn
    And player 1 ends their turn
    When player 1 walks onto the seeded neutral at (5,2)
    Then a battle has started
    And the defending side fields an army, not neutrals
    When player 1 quick-resolves the battle
    Then the game is over with player 2 the winner
    When further actions are attempted after the game ended
    Then the action is rejected with "GameOver"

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
