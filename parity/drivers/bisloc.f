      PROGRAM BISLDR
C     Auto-generated bit-exact parity driver for BISLOC (Rusty Etch).
      INTEGER A_ID
      INTEGER A_ARR(2048)
      INTEGER A_LEN
      INTEGER A_KN
      INTEGER A_JLOC
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      A_ID = 2
      DO 101 IDX_K = 1, 2048
         A_ARR(IDX_K) = 0
  101 CONTINUE
      A_ARR(1) = -6
      A_ARR(2) = 11
      A_ARR(3) = -1
      A_ARR(4) = 7
      A_ARR(5) = 5
      A_ARR(6) = -4
      A_ARR(7) = 19
      A_ARR(8) = -3
      A_ARR(9) = 10
      A_ARR(10) = 13
      A_ARR(11) = -3
      A_ARR(12) = 15
      A_ARR(13) = 16
      A_ARR(14) = -9
      A_ARR(15) = -8
      A_ARR(16) = -7
      A_ARR(17) = 13
      A_ARR(18) = -9
      A_ARR(19) = -3
      A_ARR(20) = -1
      A_ARR(21) = -3
      A_ARR(22) = 2
      A_ARR(23) = 11
      A_ARR(24) = -5
      A_ARR(25) = 14
      A_ARR(26) = -4
      A_ARR(27) = 9
      A_ARR(28) = 5
      A_ARR(29) = 11
      A_ARR(30) = 13
      A_ARR(31) = 6
      A_ARR(32) = -6
      A_LEN = 4
      A_KN = 5
      A_JLOC = 1
      CALL BISLOC(A_ID, A_ARR, A_LEN, A_KN, A_JLOC, *102)
      RET_ALT = 0
      GO TO 103
  102 RET_ALT = 1
      GO TO 103
  103 CONTINUE
      WRITE (6, 900) 1
      WRITE (6, 908) 'ALTRET', 1, RET_ALT
      WRITE (6, 908) 'JLOC', 1, A_JLOC
C     ---- CASE 2 ----
      A_ID = 1
      DO 104 IDX_K = 1, 2048
         A_ARR(IDX_K) = 0
  104 CONTINUE
      A_ARR(1) = 3
      A_ARR(2) = -6
      A_ARR(3) = 13
      A_ARR(4) = -5
      A_ARR(5) = 10
      A_ARR(6) = 16
      A_ARR(7) = 9
      A_ARR(8) = 5
      A_ARR(9) = -3
      A_ARR(10) = -5
      A_ARR(11) = 8
      A_ARR(12) = 5
      A_ARR(13) = 18
      A_ARR(14) = 14
      A_ARR(15) = -2
      A_ARR(16) = 4
      A_ARR(17) = 2
      A_ARR(18) = -2
      A_ARR(19) = -4
      A_ARR(20) = 20
      A_ARR(21) = 3
      A_ARR(22) = -8
      A_ARR(23) = 0
      A_ARR(24) = 20
      A_ARR(25) = 5
      A_ARR(26) = -1
      A_ARR(27) = 8
      A_ARR(28) = -7
      A_ARR(29) = -1
      A_ARR(30) = -5
      A_ARR(31) = -9
      A_ARR(32) = 11
      A_LEN = 3
      A_KN = 1
      A_JLOC = 1
      CALL BISLOC(A_ID, A_ARR, A_LEN, A_KN, A_JLOC, *105)
      RET_ALT = 0
      GO TO 106
  105 RET_ALT = 1
      GO TO 106
  106 CONTINUE
      WRITE (6, 900) 2
      WRITE (6, 908) 'ALTRET', 1, RET_ALT
      WRITE (6, 908) 'JLOC', 1, A_JLOC
C     ---- CASE 3 ----
      A_ID = 3
      DO 107 IDX_K = 1, 2048
         A_ARR(IDX_K) = 0
  107 CONTINUE
      A_ARR(1) = 17
      A_ARR(2) = -9
      A_ARR(3) = 9
      A_ARR(4) = 6
      A_ARR(5) = 11
      A_ARR(6) = -10
      A_ARR(7) = 6
      A_ARR(8) = 17
      A_ARR(9) = 7
      A_ARR(10) = 2
      A_ARR(11) = -10
      A_ARR(12) = 1
      A_ARR(13) = -8
      A_ARR(14) = 17
      A_ARR(15) = 4
      A_ARR(16) = -7
      A_ARR(17) = -10
      A_ARR(18) = 14
      A_ARR(19) = 2
      A_ARR(20) = -1
      A_ARR(21) = 13
      A_ARR(22) = -6
      A_ARR(23) = 15
      A_ARR(24) = -8
      A_ARR(25) = -7
      A_ARR(26) = -7
      A_ARR(27) = 11
      A_ARR(28) = 12
      A_ARR(29) = 3
      A_ARR(30) = 8
      A_ARR(31) = 12
      A_ARR(32) = 17
      A_LEN = 6
      A_KN = 2
      A_JLOC = 4
      CALL BISLOC(A_ID, A_ARR, A_LEN, A_KN, A_JLOC, *108)
      RET_ALT = 0
      GO TO 109
  108 RET_ALT = 1
      GO TO 109
  109 CONTINUE
      WRITE (6, 900) 3
      WRITE (6, 908) 'ALTRET', 1, RET_ALT
      WRITE (6, 908) 'JLOC', 1, A_JLOC
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
      END
