      PROGRAM MAXDDR
C     Auto-generated bit-exact parity driver for MAXDGR (Rusty Etch).
      INTEGER CMN_BANDS(2048)
      COMMON /BANDS/ CMN_BANDS
      INTEGER A_NC
      INTEGER A_IC(2048)
      INTEGER A_IDEG(2048)
      INTEGER MAXDGR, RES_VAL
      EXTERNAL MAXDGR
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         CMN_BANDS(IDX_K) = 0
  101 CONTINUE
      CMN_BANDS(1) = 1
      CMN_BANDS(2) = 2
      CMN_BANDS(3) = 3
      CMN_BANDS(4) = 4
      CMN_BANDS(5) = 5
      CMN_BANDS(6) = 6
      CMN_BANDS(7) = 0
      CMN_BANDS(8) = 1
      CMN_BANDS(9) = 2
      CMN_BANDS(10) = 3
      CMN_BANDS(11) = 4
      CMN_BANDS(12) = 5
      CMN_BANDS(13) = 6
      CMN_BANDS(14) = 0
      CMN_BANDS(15) = 1
      CMN_BANDS(16) = 2
      A_NC = 4
      DO 102 IDX_K = 1, 2048
         A_IC(IDX_K) = 0
  102 CONTINUE
      A_IC(1) = 11
      A_IC(2) = 12
      A_IC(3) = 13
      A_IC(4) = 9
      A_IC(5) = -5
      A_IC(6) = 5
      A_IC(7) = 4
      A_IC(8) = 1
      A_IC(9) = 17
      A_IC(10) = 14
      A_IC(11) = -5
      A_IC(12) = 4
      A_IC(13) = -9
      A_IC(14) = -5
      A_IC(15) = -6
      A_IC(16) = 12
      A_IC(17) = 11
      A_IC(18) = -5
      A_IC(19) = 5
      A_IC(20) = -4
      A_IC(21) = 2
      A_IC(22) = 6
      A_IC(23) = -9
      A_IC(24) = 16
      A_IC(25) = 7
      A_IC(26) = -9
      A_IC(27) = -8
      A_IC(28) = 13
      A_IC(29) = 2
      A_IC(30) = -9
      A_IC(31) = -8
      A_IC(32) = 4
      DO 103 IDX_K = 1, 2048
         A_IDEG(IDX_K) = 0
  103 CONTINUE
      A_IDEG(1) = 2
      A_IDEG(2) = 2
      A_IDEG(3) = 2
      A_IDEG(4) = 5
      A_IDEG(5) = 14
      A_IDEG(6) = 15
      A_IDEG(7) = -2
      A_IDEG(8) = -10
      A_IDEG(9) = 9
      A_IDEG(10) = -9
      A_IDEG(11) = -7
      A_IDEG(12) = 10
      A_IDEG(13) = 19
      A_IDEG(14) = -5
      A_IDEG(15) = 8
      A_IDEG(16) = -8
      A_IDEG(17) = 3
      A_IDEG(18) = -10
      A_IDEG(19) = 1
      A_IDEG(20) = 16
      A_IDEG(21) = 19
      A_IDEG(22) = 6
      A_IDEG(23) = 7
      A_IDEG(24) = -5
      A_IDEG(25) = 9
      A_IDEG(26) = 4
      A_IDEG(27) = -6
      A_IDEG(28) = -10
      A_IDEG(29) = -8
      A_IDEG(30) = 1
      A_IDEG(31) = 1
      A_IDEG(32) = 20
      RES_VAL = MAXDGR(A_NC, A_IC, A_IDEG)
      WRITE (6, 900) 1
      WRITE (6, 908) 'RET', 1, RES_VAL
      DO 104 IDX_K = 1, 2048
         IF (CMN_BANDS(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BANDS', IDX_K, CMN_BANDS(IDX_K)
         END IF
  104 CONTINUE
C     ---- CASE 2 ----
      DO 105 IDX_K = 1, 2048
         CMN_BANDS(IDX_K) = 0
  105 CONTINUE
      CMN_BANDS(1) = 4
      CMN_BANDS(2) = 5
      CMN_BANDS(3) = 6
      CMN_BANDS(4) = 0
      CMN_BANDS(5) = 1
      CMN_BANDS(6) = 2
      CMN_BANDS(7) = 3
      CMN_BANDS(8) = 4
      CMN_BANDS(9) = 5
      CMN_BANDS(10) = 6
      CMN_BANDS(11) = 0
      CMN_BANDS(12) = 1
      CMN_BANDS(13) = 2
      CMN_BANDS(14) = 3
      CMN_BANDS(15) = 4
      CMN_BANDS(16) = 5
      A_NC = 1
      DO 106 IDX_K = 1, 2048
         A_IC(IDX_K) = 0
  106 CONTINUE
      A_IC(1) = -7
      A_IC(2) = 6
      A_IC(3) = -8
      A_IC(4) = 2
      A_IC(5) = -8
      A_IC(6) = 13
      A_IC(7) = 6
      A_IC(8) = 13
      A_IC(9) = 10
      A_IC(10) = 16
      A_IC(11) = -9
      A_IC(12) = -5
      A_IC(13) = 14
      A_IC(14) = 14
      A_IC(15) = -9
      A_IC(16) = 16
      A_IC(17) = 20
      A_IC(18) = 5
      A_IC(19) = -2
      A_IC(20) = 15
      A_IC(21) = 3
      A_IC(22) = 11
      A_IC(23) = 0
      A_IC(24) = 17
      A_IC(25) = 5
      A_IC(26) = 15
      A_IC(27) = -10
      A_IC(28) = 3
      A_IC(29) = 17
      A_IC(30) = -8
      A_IC(31) = 0
      A_IC(32) = -3
      DO 107 IDX_K = 1, 2048
         A_IDEG(IDX_K) = 0
  107 CONTINUE
      A_IDEG(1) = 6
      A_IDEG(2) = -2
      A_IDEG(3) = 9
      A_IDEG(4) = 13
      A_IDEG(5) = -5
      A_IDEG(6) = -4
      A_IDEG(7) = -8
      A_IDEG(8) = 7
      A_IDEG(9) = 4
      A_IDEG(10) = -3
      A_IDEG(11) = -2
      A_IDEG(12) = -10
      A_IDEG(13) = 12
      A_IDEG(14) = 8
      A_IDEG(15) = 3
      A_IDEG(16) = 9
      A_IDEG(17) = 11
      A_IDEG(18) = -2
      A_IDEG(19) = 18
      A_IDEG(20) = -7
      A_IDEG(21) = 11
      A_IDEG(22) = -10
      A_IDEG(23) = -9
      A_IDEG(24) = 7
      A_IDEG(25) = 5
      A_IDEG(26) = 17
      A_IDEG(27) = 12
      A_IDEG(28) = 18
      A_IDEG(29) = 18
      A_IDEG(30) = 14
      A_IDEG(31) = 4
      A_IDEG(32) = -1
      RES_VAL = MAXDGR(A_NC, A_IC, A_IDEG)
      WRITE (6, 900) 2
      WRITE (6, 908) 'RET', 1, RES_VAL
      DO 108 IDX_K = 1, 2048
         IF (CMN_BANDS(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BANDS', IDX_K, CMN_BANDS(IDX_K)
         END IF
  108 CONTINUE
C     ---- CASE 3 ----
      DO 109 IDX_K = 1, 2048
         CMN_BANDS(IDX_K) = 0
  109 CONTINUE
      CMN_BANDS(1) = 0
      CMN_BANDS(2) = 1
      CMN_BANDS(3) = 2
      CMN_BANDS(4) = 3
      CMN_BANDS(5) = 4
      CMN_BANDS(6) = 5
      CMN_BANDS(7) = 6
      CMN_BANDS(8) = 0
      CMN_BANDS(9) = 1
      CMN_BANDS(10) = 2
      CMN_BANDS(11) = 3
      CMN_BANDS(12) = 4
      CMN_BANDS(13) = 5
      CMN_BANDS(14) = 6
      CMN_BANDS(15) = 0
      CMN_BANDS(16) = 1
      A_NC = 2
      DO 110 IDX_K = 1, 2048
         A_IC(IDX_K) = 0
  110 CONTINUE
      A_IC(1) = 6
      A_IC(2) = 16
      A_IC(3) = -1
      A_IC(4) = 13
      A_IC(5) = 5
      A_IC(6) = 14
      A_IC(7) = 19
      A_IC(8) = 3
      A_IC(9) = 1
      A_IC(10) = -4
      A_IC(11) = 15
      A_IC(12) = -1
      A_IC(13) = -5
      A_IC(14) = -1
      A_IC(15) = 2
      A_IC(16) = -2
      A_IC(17) = 10
      A_IC(18) = -7
      A_IC(19) = 1
      A_IC(20) = 15
      A_IC(21) = 16
      A_IC(22) = -1
      A_IC(23) = 5
      A_IC(24) = 9
      A_IC(25) = 17
      A_IC(26) = 17
      A_IC(27) = 17
      A_IC(28) = 12
      A_IC(29) = 15
      A_IC(30) = 7
      A_IC(31) = 15
      A_IC(32) = 0
      DO 111 IDX_K = 1, 2048
         A_IDEG(IDX_K) = 0
  111 CONTINUE
      A_IDEG(1) = 11
      A_IDEG(2) = 12
      A_IDEG(3) = 5
      A_IDEG(4) = 17
      A_IDEG(5) = -8
      A_IDEG(6) = 14
      A_IDEG(7) = -8
      A_IDEG(8) = -9
      A_IDEG(9) = 11
      A_IDEG(10) = -2
      A_IDEG(11) = 11
      A_IDEG(12) = 4
      A_IDEG(13) = -7
      A_IDEG(14) = 15
      A_IDEG(15) = 2
      A_IDEG(16) = -7
      A_IDEG(17) = -9
      A_IDEG(18) = 4
      A_IDEG(19) = -9
      A_IDEG(20) = 17
      A_IDEG(21) = -2
      A_IDEG(22) = 4
      A_IDEG(23) = 5
      A_IDEG(24) = 8
      A_IDEG(25) = -1
      A_IDEG(26) = -7
      A_IDEG(27) = -8
      A_IDEG(28) = 5
      A_IDEG(29) = 13
      A_IDEG(30) = 9
      A_IDEG(31) = 6
      A_IDEG(32) = 15
      RES_VAL = MAXDGR(A_NC, A_IC, A_IDEG)
      WRITE (6, 900) 3
      WRITE (6, 908) 'RET', 1, RES_VAL
      DO 112 IDX_K = 1, 2048
         IF (CMN_BANDS(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BANDS', IDX_K, CMN_BANDS(IDX_K)
         END IF
  112 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
      END
