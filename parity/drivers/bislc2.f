      PROGRAM BISLDR
C     Auto-generated bit-exact parity driver for BISLC2 (Rusty Etch).
      INTEGER A_ID(2048)
      INTEGER A_AA(2048)
      INTEGER A_NC
      INTEGER A_NR
      INTEGER A_LOC
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         A_ID(IDX_K) = 0
  101 CONTINUE
      A_ID(1) = 12
      A_ID(2) = -5
      A_ID(3) = 0
      A_ID(4) = -7
      A_ID(5) = 17
      A_ID(6) = 3
      A_ID(7) = 18
      A_ID(8) = 2
      A_ID(9) = 7
      A_ID(10) = -3
      A_ID(11) = -9
      A_ID(12) = 4
      A_ID(13) = 12
      A_ID(14) = 15
      A_ID(15) = -7
      A_ID(16) = 13
      A_ID(17) = 17
      A_ID(18) = 1
      A_ID(19) = 19
      A_ID(20) = 8
      A_ID(21) = -3
      A_ID(22) = 6
      A_ID(23) = 7
      A_ID(24) = 16
      A_ID(25) = -2
      A_ID(26) = 5
      A_ID(27) = -3
      A_ID(28) = -8
      A_ID(29) = 5
      A_ID(30) = -2
      A_ID(31) = 9
      A_ID(32) = 14
      DO 102 IDX_K = 1, 2048
         A_AA(IDX_K) = 0
  102 CONTINUE
      A_AA(1) = 15
      A_AA(2) = 8
      A_AA(3) = 2
      A_AA(4) = -7
      A_AA(5) = 9
      A_AA(6) = -3
      A_AA(7) = 0
      A_AA(8) = 1
      A_AA(9) = 2
      A_AA(10) = -6
      A_AA(11) = 1
      A_AA(12) = 9
      A_AA(13) = 3
      A_AA(14) = 10
      A_AA(15) = 17
      A_AA(16) = 8
      A_AA(17) = 15
      A_AA(18) = 14
      A_AA(19) = 3
      A_AA(20) = -8
      A_AA(21) = 10
      A_AA(22) = 3
      A_AA(23) = 6
      A_AA(24) = -3
      A_AA(25) = 16
      A_AA(26) = 3
      A_AA(27) = 0
      A_AA(28) = -4
      A_AA(29) = 17
      A_AA(30) = 13
      A_AA(31) = 4
      A_AA(32) = -3
      A_NC = 4
      A_NR = 2
      A_LOC = 4
      CALL BISLC2(A_ID, A_AA, A_NC, A_NR, A_LOC, *103)
      RET_ALT = 0
      GO TO 104
  103 RET_ALT = 1
      GO TO 104
  104 CONTINUE
      WRITE (6, 900) 1
      WRITE (6, 908) 'ALTRET', 1, RET_ALT
      WRITE (6, 908) 'LOC', 1, A_LOC
C     ---- CASE 2 ----
      DO 105 IDX_K = 1, 2048
         A_ID(IDX_K) = 0
  105 CONTINUE
      A_ID(1) = 6
      A_ID(2) = 8
      A_ID(3) = 15
      A_ID(4) = -10
      A_ID(5) = 5
      A_ID(6) = 15
      A_ID(7) = 6
      A_ID(8) = -2
      A_ID(9) = 2
      A_ID(10) = 15
      A_ID(11) = 7
      A_ID(12) = -1
      A_ID(13) = 3
      A_ID(14) = 3
      A_ID(15) = 12
      A_ID(16) = 11
      A_ID(17) = 6
      A_ID(18) = -5
      A_ID(19) = 11
      A_ID(20) = -5
      A_ID(21) = -2
      A_ID(22) = -6
      A_ID(23) = 16
      A_ID(24) = 19
      A_ID(25) = 2
      A_ID(26) = 13
      A_ID(27) = 18
      A_ID(28) = 3
      A_ID(29) = -4
      A_ID(30) = 9
      A_ID(31) = 5
      A_ID(32) = 14
      DO 106 IDX_K = 1, 2048
         A_AA(IDX_K) = 0
  106 CONTINUE
      A_AA(1) = -6
      A_AA(2) = 15
      A_AA(3) = 16
      A_AA(4) = 20
      A_AA(5) = 12
      A_AA(6) = -3
      A_AA(7) = 4
      A_AA(8) = 11
      A_AA(9) = -2
      A_AA(10) = 0
      A_AA(11) = 8
      A_AA(12) = -10
      A_AA(13) = 11
      A_AA(14) = 15
      A_AA(15) = 12
      A_AA(16) = -5
      A_AA(17) = 2
      A_AA(18) = 14
      A_AA(19) = 9
      A_AA(20) = 13
      A_AA(21) = 6
      A_AA(22) = -10
      A_AA(23) = -1
      A_AA(24) = -9
      A_AA(25) = 16
      A_AA(26) = 1
      A_AA(27) = 2
      A_AA(28) = -1
      A_AA(29) = -1
      A_AA(30) = 1
      A_AA(31) = -8
      A_AA(32) = -3
      A_NC = 1
      A_NR = 1
      A_LOC = 1
      CALL BISLC2(A_ID, A_AA, A_NC, A_NR, A_LOC, *107)
      RET_ALT = 0
      GO TO 108
  107 RET_ALT = 1
      GO TO 108
  108 CONTINUE
      WRITE (6, 900) 2
      WRITE (6, 908) 'ALTRET', 1, RET_ALT
      WRITE (6, 908) 'LOC', 1, A_LOC
C     ---- CASE 3 ----
      DO 109 IDX_K = 1, 2048
         A_ID(IDX_K) = 0
  109 CONTINUE
      A_ID(1) = 1
      A_ID(2) = 1
      A_ID(3) = 0
      A_ID(4) = -8
      A_ID(5) = 13
      A_ID(6) = 4
      A_ID(7) = 20
      A_ID(8) = 19
      A_ID(9) = -1
      A_ID(10) = 16
      A_ID(11) = 19
      A_ID(12) = -6
      A_ID(13) = 9
      A_ID(14) = 1
      A_ID(15) = 9
      A_ID(16) = -6
      A_ID(17) = 10
      A_ID(18) = 10
      A_ID(19) = -8
      A_ID(20) = 11
      A_ID(21) = -9
      A_ID(22) = 10
      A_ID(23) = 4
      A_ID(24) = -3
      A_ID(25) = 14
      A_ID(26) = 8
      A_ID(27) = -5
      A_ID(28) = -2
      A_ID(29) = 0
      A_ID(30) = 9
      A_ID(31) = 6
      A_ID(32) = 4
      DO 110 IDX_K = 1, 2048
         A_AA(IDX_K) = 0
  110 CONTINUE
      A_AA(1) = 5
      A_AA(2) = -5
      A_AA(3) = -1
      A_AA(4) = 9
      A_AA(5) = 2
      A_AA(6) = -3
      A_AA(7) = 10
      A_AA(8) = 20
      A_AA(9) = 18
      A_AA(10) = -6
      A_AA(11) = 3
      A_AA(12) = 0
      A_AA(13) = 2
      A_AA(14) = 10
      A_AA(15) = 4
      A_AA(16) = 8
      A_AA(17) = -4
      A_AA(18) = 2
      A_AA(19) = -3
      A_AA(20) = -2
      A_AA(21) = 20
      A_AA(22) = 1
      A_AA(23) = 1
      A_AA(24) = -9
      A_AA(25) = 1
      A_AA(26) = -9
      A_AA(27) = -2
      A_AA(28) = 10
      A_AA(29) = 4
      A_AA(30) = 14
      A_AA(31) = 14
      A_AA(32) = 13
      A_NC = 4
      A_NR = 5
      A_LOC = 2
      CALL BISLC2(A_ID, A_AA, A_NC, A_NR, A_LOC, *111)
      RET_ALT = 0
      GO TO 112
  111 RET_ALT = 1
      GO TO 112
  112 CONTINUE
      WRITE (6, 900) 3
      WRITE (6, 908) 'ALTRET', 1, RET_ALT
      WRITE (6, 908) 'LOC', 1, A_LOC
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
      END
