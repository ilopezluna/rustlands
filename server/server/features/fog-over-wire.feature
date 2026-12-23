Feature: Fog of war over the wire
  The snapshot is personalized per seat (M13-T3): a player's payload never
  carries a unit that player has not got in sight.

  Scenario: A fresh match withholds the stacks outside the player's sight
    Given a live match with a 60-second per-turn timer
    Then the view's seen bitmap covers the map
    And the seen bitmap marks player 1's hero tile
    And the view sends the neutral stack on (5,2)
    And no neutral outside player 1's sight rides the view
