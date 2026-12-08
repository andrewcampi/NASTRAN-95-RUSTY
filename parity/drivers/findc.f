      PROGRAM FINDDR
C     Auto-generated bit-exact parity driver for FINDC (Rusty Etch).
      INTEGER A_B
      INTEGER A_BBAR
      INTEGER A_N
      INTEGER A_IX(2048)
      INTEGER A_JX(2048)
      INTEGER FINDC, RES_VAL
      EXTERNAL FINDC
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      A_B = 5
      A_BBAR = 3
      A_N = 4
      DO 101 IDX_K = 1, 2048
         A_IX(IDX_K) = 0
  101 CONTINUE
      A_IX(1) = -4
      A_IX(2) = 18
      A_IX(3) = 2
      A_IX(4) = -6
      A_IX(5) = 9
      A_IX(6) = 8
      A_IX(7) = 3
      A_IX(8) = 14
      A_IX(9) = 1
      A_IX(10) = 5
      A_IX(11) = -4
      A_IX(12) = -1
      A_IX(13) = -6
      A_IX(14) = 1
      A_IX(15) = 0
      A_IX(16) = 1
      A_IX(17) = -7
      A_IX(18) = -2
      A_IX(19) = -1
      A_IX(20) = 1
      A_IX(21) = -9
      A_IX(22) = 9
      A_IX(23) = 9
      A_IX(24) = 9
      A_IX(25) = 4
      A_IX(26) = -7
      A_IX(27) = -5
      A_IX(28) = 14
      A_IX(29) = 5
      A_IX(30) = 6
      A_IX(31) = -6
      A_IX(32) = -4
      DO 102 IDX_K = 1, 2048
         A_JX(IDX_K) = 0
  102 CONTINUE
      A_JX(1) = 2
      A_JX(2) = -1
      A_JX(3) = -4
      A_JX(4) = 18
      A_JX(5) = -8
      A_JX(6) = 9
      A_JX(7) = -1
      A_JX(8) = 9
      A_JX(9) = 16
      A_JX(10) = -4
      A_JX(11) = -1
      A_JX(12) = -8
      A_JX(13) = 2
      A_JX(14) = 14
      A_JX(15) = 14
      A_JX(16) = -3
      A_JX(17) = -1
      A_JX(18) = -3
      A_JX(19) = 8
      A_JX(20) = 1
      A_JX(21) = 15
      A_JX(22) = 3
      A_JX(23) = 11
      A_JX(24) = -2
      A_JX(25) = -4
      A_JX(26) = 11
      A_JX(27) = -8
      A_JX(28) = -1
      A_JX(29) = -10
      A_JX(30) = -2
      A_JX(31) = 2
      A_JX(32) = -8
      RES_VAL = FINDC(A_B, A_BBAR, A_N, A_IX, A_JX)
      WRITE (6, 900) 1
      WRITE (6, 908) 'RET', 1, RES_VAL
      DO 103 IDX_K = 1, 2048
         IF (A_JX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'JX', IDX_K, A_JX(IDX_K)
         END IF
  103 CONTINUE
C     ---- CASE 2 ----
      A_B = 1
      A_BBAR = 1
      A_N = 3
      DO 104 IDX_K = 1, 2048
         A_IX(IDX_K) = 0
  104 CONTINUE
      A_IX(1) = 3
      A_IX(2) = -1
      A_IX(3) = -5
      A_IX(4) = 11
      A_IX(5) = -4
      A_IX(6) = -4
      A_IX(7) = 8
      A_IX(8) = 6
      A_IX(9) = -10
      A_IX(10) = 15
      A_IX(11) = 7
      A_IX(12) = 6
      A_IX(13) = 1
      A_IX(14) = 8
      A_IX(15) = -8
      A_IX(16) = 10
      A_IX(17) = 18
      A_IX(18) = -5
      A_IX(19) = 2
      A_IX(20) = 15
      A_IX(21) = 9
      A_IX(22) = -2
      A_IX(23) = 8
      A_IX(24) = 10
      A_IX(25) = 8
      A_IX(26) = 8
      A_IX(27) = 13
      A_IX(28) = 13
      A_IX(29) = 13
      A_IX(30) = 4
      A_IX(31) = 9
      A_IX(32) = 14
      DO 105 IDX_K = 1, 2048
         A_JX(IDX_K) = 0
  105 CONTINUE
      A_JX(1) = -4
      A_JX(2) = -10
      A_JX(3) = -4
      A_JX(4) = -10
      A_JX(5) = 11
      A_JX(6) = 1
      A_JX(7) = 2
      A_JX(8) = -2
      A_JX(9) = 14
      A_JX(10) = -10
      A_JX(11) = 13
      A_JX(12) = -4
      A_JX(13) = -9
      A_JX(14) = 3
      A_JX(15) = -8
      A_JX(16) = 11
      A_JX(17) = 8
      A_JX(18) = 8
      A_JX(19) = -4
      A_JX(20) = -4
      A_JX(21) = 16
      A_JX(22) = 13
      A_JX(23) = 10
      A_JX(24) = -9
      A_JX(25) = 2
      A_JX(26) = 6
      A_JX(27) = 12
      A_JX(28) = 16
      A_JX(29) = 1
      A_JX(30) = 2
      A_JX(31) = -4
      A_JX(32) = -3
      RES_VAL = FINDC(A_B, A_BBAR, A_N, A_IX, A_JX)
      WRITE (6, 900) 2
      WRITE (6, 908) 'RET', 1, RES_VAL
      DO 106 IDX_K = 1, 2048
         IF (A_JX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'JX', IDX_K, A_JX(IDX_K)
         END IF
  106 CONTINUE
C     ---- CASE 3 ----
      A_B = 2
      A_BBAR = 2
      A_N = 6
      DO 107 IDX_K = 1, 2048
         A_IX(IDX_K) = 0
  107 CONTINUE
      A_IX(1) = 4
      A_IX(2) = 19
      A_IX(3) = 12
      A_IX(4) = 4
      A_IX(5) = 0
      A_IX(6) = -8
      A_IX(7) = -5
      A_IX(8) = 20
      A_IX(9) = -4
      A_IX(10) = 9
      A_IX(11) = 7
      A_IX(12) = -10
      A_IX(13) = 8
      A_IX(14) = 16
      A_IX(15) = 15
      A_IX(16) = 15
      A_IX(17) = 19
      A_IX(18) = 0
      A_IX(19) = 6
      A_IX(20) = 3
      A_IX(21) = -1
      A_IX(22) = -6
      A_IX(23) = -8
      A_IX(24) = 4
      A_IX(25) = 18
      A_IX(26) = 15
      A_IX(27) = 1
      A_IX(28) = 4
      A_IX(29) = -1
      A_IX(30) = -5
      A_IX(31) = -7
      A_IX(32) = 2
      DO 108 IDX_K = 1, 2048
         A_JX(IDX_K) = 0
  108 CONTINUE
      A_JX(1) = 3
      A_JX(2) = 16
      A_JX(3) = 5
      A_JX(4) = 12
      A_JX(5) = -2
      A_JX(6) = -8
      A_JX(7) = 4
      A_JX(8) = 19
      A_JX(9) = -5
      A_JX(10) = 4
      A_JX(11) = 18
      A_JX(12) = -9
      A_JX(13) = 1
      A_JX(14) = 7
      A_JX(15) = 2
      A_JX(16) = 20
      A_JX(17) = 19
      A_JX(18) = 4
      A_JX(19) = -4
      A_JX(20) = 19
      A_JX(21) = 0
      A_JX(22) = -10
      A_JX(23) = -5
      A_JX(24) = 20
      A_JX(25) = 20
      A_JX(26) = -3
      A_JX(27) = -8
      A_JX(28) = 14
      A_JX(29) = -2
      A_JX(30) = -6
      A_JX(31) = -9
      A_JX(32) = 10
      RES_VAL = FINDC(A_B, A_BBAR, A_N, A_IX, A_JX)
      WRITE (6, 900) 3
      WRITE (6, 908) 'RET', 1, RES_VAL
      DO 109 IDX_K = 1, 2048
         IF (A_JX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'JX', IDX_K, A_JX(IDX_K)
         END IF
  109 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
      END
