      PROGRAM GELODR
C     Auto-generated bit-exact parity driver for GELOOP (Rusty Etch).
      REAL A_RBUF(50)
      INTEGER A_BUF(50)
      REAL A_XX
      REAL A_YY
      REAL A_ZZ
      REAL A_HC1
      REAL A_HC2
      REAL A_HC3
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 50
         A_RBUF(IDX_K) = 0.0E0
  101 CONTINUE
      A_RBUF(1) = -1.750000E0
      A_RBUF(2) = -2.750000E0
      A_RBUF(3) = -2.750000E0
      A_RBUF(4) = -1.000000E0
      A_RBUF(5) = -1.750000E0
      A_RBUF(6) = 3.500000E0
      A_RBUF(7) = -3.500000E0
      A_RBUF(8) = -1.250000E0
      A_RBUF(9) = 0.250000E0
      A_RBUF(10) = -2.750000E0
      A_RBUF(11) = 3.250000E0
      A_RBUF(12) = -2.500000E0
      A_RBUF(13) = 2.250000E0
      A_RBUF(14) = 2.000000E0
      A_RBUF(15) = -2.750000E0
      A_RBUF(16) = -2.250000E0
      A_RBUF(17) = 3.500000E0
      A_RBUF(18) = -1.500000E0
      A_RBUF(19) = -2.000000E0
      A_RBUF(20) = 3.750000E0
      A_RBUF(21) = 3.250000E0
      A_RBUF(22) = 1.750000E0
      A_RBUF(23) = -1.250000E0
      A_RBUF(24) = -3.500000E0
      A_RBUF(25) = -3.250000E0
      A_RBUF(26) = 0.500000E0
      A_RBUF(27) = 2.500000E0
      A_RBUF(28) = -2.500000E0
      A_RBUF(29) = -1.000000E0
      A_RBUF(30) = 0.500000E0
      A_RBUF(31) = -3.500000E0
      A_RBUF(32) = -2.000000E0
      DO 102 IDX_K = 1, 50
         A_BUF(IDX_K) = 0
  102 CONTINUE
      A_BUF(1) = -4
      A_BUF(2) = 4
      A_BUF(3) = 0
      A_BUF(4) = 19
      A_BUF(5) = -7
      A_BUF(6) = 19
      A_BUF(7) = -2
      A_BUF(8) = -6
      A_BUF(9) = 1
      A_BUF(10) = 17
      A_BUF(11) = -10
      A_BUF(12) = 3
      A_BUF(13) = 18
      A_BUF(14) = -4
      A_BUF(15) = 6
      A_BUF(16) = 1
      A_BUF(17) = -7
      A_BUF(18) = 6
      A_BUF(19) = 13
      A_BUF(20) = 2
      A_BUF(21) = 5
      A_BUF(22) = 15
      A_BUF(23) = 16
      A_BUF(24) = -4
      A_BUF(25) = 16
      A_BUF(26) = -7
      A_BUF(27) = 9
      A_BUF(28) = 4
      A_BUF(29) = 10
      A_BUF(30) = 12
      A_BUF(31) = -9
      A_BUF(32) = 17
      A_XX = -2.750000E0
      A_YY = 0.750000E0
      A_ZZ = -0.750000E0
      A_HC1 = 0.750000E0
      A_HC2 = 0.250000E0
      A_HC3 = -0.500000E0
      CALL GELOOP(A_RBUF, A_BUF, A_XX, A_YY, A_ZZ, A_HC1, A_HC2, A_HC3)
      WRITE (6, 900) 1
      WRITE (6, 908) 'HC1', 1, A_HC1
      WRITE (6, 908) 'HC2', 1, A_HC2
      WRITE (6, 908) 'HC3', 1, A_HC3
C     ---- CASE 2 ----
      DO 103 IDX_K = 1, 50
         A_RBUF(IDX_K) = 0.0E0
  103 CONTINUE
      A_RBUF(1) = 0.000000E0
      A_RBUF(2) = 0.000000E0
      A_RBUF(3) = 0.000000E0
      A_RBUF(4) = 1.000000E0
      A_RBUF(5) = -3.250000E0
      A_RBUF(6) = 2.750000E0
      A_RBUF(7) = -2.000000E0
      A_RBUF(8) = -2.000000E0
      A_RBUF(9) = 2.500000E0
      A_RBUF(10) = 0.750000E0
      A_RBUF(11) = 3.250000E0
      A_RBUF(12) = 0.000000E0
      A_RBUF(13) = 1.500000E0
      A_RBUF(14) = 2.250000E0
      A_RBUF(15) = -1.250000E0
      A_RBUF(16) = -3.500000E0
      A_RBUF(17) = -1.500000E0
      A_RBUF(18) = 2.000000E0
      A_RBUF(19) = 2.750000E0
      A_RBUF(20) = -1.000000E0
      A_RBUF(21) = 0.250000E0
      A_RBUF(22) = -3.750000E0
      A_RBUF(23) = -1.750000E0
      A_RBUF(24) = -1.500000E0
      A_RBUF(25) = -3.250000E0
      A_RBUF(26) = 1.500000E0
      A_RBUF(27) = -1.000000E0
      A_RBUF(28) = 3.500000E0
      A_RBUF(29) = 0.250000E0
      A_RBUF(30) = 0.750000E0
      A_RBUF(31) = 1.250000E0
      A_RBUF(32) = 1.500000E0
      DO 104 IDX_K = 1, 50
         A_BUF(IDX_K) = 0
  104 CONTINUE
      A_BUF(1) = 17
      A_BUF(2) = -2
      A_BUF(3) = 0
      A_BUF(4) = 2
      A_BUF(5) = -7
      A_BUF(6) = 11
      A_BUF(7) = 13
      A_BUF(8) = 4
      A_BUF(9) = 18
      A_BUF(10) = 3
      A_BUF(11) = 16
      A_BUF(12) = 8
      A_BUF(13) = -10
      A_BUF(14) = 3
      A_BUF(15) = 13
      A_BUF(16) = 7
      A_BUF(17) = 0
      A_BUF(18) = 4
      A_BUF(19) = 3
      A_BUF(20) = -4
      A_BUF(21) = 20
      A_BUF(22) = 3
      A_BUF(23) = -1
      A_BUF(24) = 4
      A_BUF(25) = 14
      A_BUF(26) = 17
      A_BUF(27) = -8
      A_BUF(28) = 2
      A_BUF(29) = 1
      A_BUF(30) = 0
      A_BUF(31) = -2
      A_BUF(32) = 6
      A_XX = 1.500000E0
      A_YY = -3.750000E0
      A_ZZ = 0.750000E0
      A_HC1 = -3.500000E0
      A_HC2 = -0.500000E0
      A_HC3 = 2.250000E0
      CALL GELOOP(A_RBUF, A_BUF, A_XX, A_YY, A_ZZ, A_HC1, A_HC2, A_HC3)
      WRITE (6, 900) 2
      WRITE (6, 908) 'HC1', 1, A_HC1
      WRITE (6, 908) 'HC2', 1, A_HC2
      WRITE (6, 908) 'HC3', 1, A_HC3
C     ---- CASE 3 ----
      DO 105 IDX_K = 1, 50
         A_RBUF(IDX_K) = 0.0E0
  105 CONTINUE
      A_RBUF(1) = -3.250000E0
      A_RBUF(2) = 1.250000E0
      A_RBUF(3) = 1.000000E0
      A_RBUF(4) = 1.000000E0
      A_RBUF(5) = 2.500000E0
      A_RBUF(6) = -1.000000E0
      A_RBUF(7) = -1.750000E0
      A_RBUF(8) = -3.250000E0
      A_RBUF(9) = -1.000000E0
      A_RBUF(10) = 3.500000E0
      A_RBUF(11) = 2.250000E0
      A_RBUF(12) = -1.250000E0
      A_RBUF(13) = -2.250000E0
      A_RBUF(14) = -1.000000E0
      A_RBUF(15) = -3.250000E0
      A_RBUF(16) = 2.500000E0
      A_RBUF(17) = -1.250000E0
      A_RBUF(18) = -1.000000E0
      A_RBUF(19) = -0.750000E0
      A_RBUF(20) = 3.250000E0
      A_RBUF(21) = 2.000000E0
      A_RBUF(22) = -2.250000E0
      A_RBUF(23) = 2.000000E0
      A_RBUF(24) = 0.750000E0
      A_RBUF(25) = -0.500000E0
      A_RBUF(26) = 1.500000E0
      A_RBUF(27) = -0.500000E0
      A_RBUF(28) = 3.500000E0
      A_RBUF(29) = -3.250000E0
      A_RBUF(30) = -3.250000E0
      A_RBUF(31) = 1.250000E0
      A_RBUF(32) = 1.000000E0
      DO 106 IDX_K = 1, 50
         A_BUF(IDX_K) = 0
  106 CONTINUE
      A_BUF(1) = -7
      A_BUF(2) = 13
      A_BUF(3) = 0
      A_BUF(4) = 4
      A_BUF(5) = 18
      A_BUF(6) = 18
      A_BUF(7) = 14
      A_BUF(8) = 1
      A_BUF(9) = 4
      A_BUF(10) = 10
      A_BUF(11) = -7
      A_BUF(12) = -2
      A_BUF(13) = 3
      A_BUF(14) = 3
      A_BUF(15) = 6
      A_BUF(16) = -4
      A_BUF(17) = 10
      A_BUF(18) = 2
      A_BUF(19) = 11
      A_BUF(20) = -10
      A_BUF(21) = 16
      A_BUF(22) = 10
      A_BUF(23) = -5
      A_BUF(24) = -3
      A_BUF(25) = 10
      A_BUF(26) = -2
      A_BUF(27) = -2
      A_BUF(28) = -6
      A_BUF(29) = 5
      A_BUF(30) = 17
      A_BUF(31) = 11
      A_BUF(32) = -1
      A_XX = -3.250000E0
      A_YY = -3.500000E0
      A_ZZ = -3.750000E0
      A_HC1 = 1.250000E0
      A_HC2 = -2.250000E0
      A_HC3 = -3.250000E0
      CALL GELOOP(A_RBUF, A_BUF, A_XX, A_YY, A_ZZ, A_HC1, A_HC2, A_HC3)
      WRITE (6, 900) 3
      WRITE (6, 908) 'HC1', 1, A_HC1
      WRITE (6, 908) 'HC2', 1, A_HC2
      WRITE (6, 908) 'HC3', 1, A_HC3
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
      END
