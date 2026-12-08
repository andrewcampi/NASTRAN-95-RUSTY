      PROGRAM DSHXDR
C     Auto-generated bit-exact parity driver for DSHXDD (Rusty Etch).
      INTEGER CMN_DSBUFF(2048)
      COMMON /DSBUFF/ CMN_DSBUFF
      INTEGER A_II
      INTEGER A_IARR(10000)
      INTEGER A_LEN
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         CMN_DSBUFF(IDX_K) = 0
  101 CONTINUE
      CMN_DSBUFF(1) = 2
      CMN_DSBUFF(2) = 3
      CMN_DSBUFF(3) = 4
      CMN_DSBUFF(4) = 1
      CMN_DSBUFF(5) = 2
      CMN_DSBUFF(6) = 3
      CMN_DSBUFF(7) = 4
      CMN_DSBUFF(8) = 1
      CMN_DSBUFF(9) = 2
      CMN_DSBUFF(10) = 3
      CMN_DSBUFF(11) = 4
      CMN_DSBUFF(12) = 1
      CMN_DSBUFF(13) = 2
      CMN_DSBUFF(14) = 3
      CMN_DSBUFF(15) = 4
      CMN_DSBUFF(16) = 1
      A_II = 3
      DO 102 IDX_K = 1, 10000
         A_IARR(IDX_K) = 0
  102 CONTINUE
      A_IARR(1) = 1
      A_IARR(2) = 2
      A_IARR(3) = 3
      A_IARR(4) = 4
      A_IARR(5) = 1
      A_IARR(6) = 2
      A_IARR(7) = 3
      A_IARR(8) = 4
      A_IARR(9) = 1
      A_IARR(10) = 2
      A_IARR(11) = 3
      A_IARR(12) = 4
      A_IARR(13) = 1
      A_IARR(14) = 2
      A_IARR(15) = 3
      A_IARR(16) = 4
      A_IARR(17) = 1
      A_IARR(18) = 2
      A_IARR(19) = 3
      A_IARR(20) = 4
      A_IARR(21) = 1
      A_IARR(22) = 2
      A_IARR(23) = 3
      A_IARR(24) = 4
      A_IARR(25) = 1
      A_IARR(26) = 2
      A_IARR(27) = 3
      A_IARR(28) = 4
      A_IARR(29) = 1
      A_IARR(30) = 2
      A_IARR(31) = 3
      A_IARR(32) = 4
      A_LEN = 4
      CALL DSHXDD(A_II, A_IARR, A_LEN)
      WRITE (6, 900) 1
      DO 103 IDX_K = 1, 2048
         IF (CMN_DSBUFF(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'DSBUFF', IDX_K, CMN_DSBUFF(IDX_K)
         END IF
  103 CONTINUE
C     ---- CASE 2 ----
      DO 104 IDX_K = 1, 2048
         CMN_DSBUFF(IDX_K) = 0
  104 CONTINUE
      CMN_DSBUFF(1) = 1
      CMN_DSBUFF(2) = 2
      CMN_DSBUFF(3) = 3
      CMN_DSBUFF(4) = 4
      CMN_DSBUFF(5) = 1
      CMN_DSBUFF(6) = 2
      CMN_DSBUFF(7) = 3
      CMN_DSBUFF(8) = 4
      CMN_DSBUFF(9) = 1
      CMN_DSBUFF(10) = 2
      CMN_DSBUFF(11) = 3
      CMN_DSBUFF(12) = 4
      CMN_DSBUFF(13) = 1
      CMN_DSBUFF(14) = 2
      CMN_DSBUFF(15) = 3
      CMN_DSBUFF(16) = 4
      A_II = 1
      DO 105 IDX_K = 1, 10000
         A_IARR(IDX_K) = 0
  105 CONTINUE
      A_IARR(1) = 4
      A_IARR(2) = 1
      A_IARR(3) = 2
      A_IARR(4) = 3
      A_IARR(5) = 4
      A_IARR(6) = 1
      A_IARR(7) = 2
      A_IARR(8) = 3
      A_IARR(9) = 4
      A_IARR(10) = 1
      A_IARR(11) = 2
      A_IARR(12) = 3
      A_IARR(13) = 4
      A_IARR(14) = 1
      A_IARR(15) = 2
      A_IARR(16) = 3
      A_IARR(17) = 4
      A_IARR(18) = 1
      A_IARR(19) = 2
      A_IARR(20) = 3
      A_IARR(21) = 4
      A_IARR(22) = 1
      A_IARR(23) = 2
      A_IARR(24) = 3
      A_IARR(25) = 4
      A_IARR(26) = 1
      A_IARR(27) = 2
      A_IARR(28) = 3
      A_IARR(29) = 4
      A_IARR(30) = 1
      A_IARR(31) = 2
      A_IARR(32) = 3
      A_LEN = 3
      CALL DSHXDD(A_II, A_IARR, A_LEN)
      WRITE (6, 900) 2
      DO 106 IDX_K = 1, 2048
         IF (CMN_DSBUFF(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'DSBUFF', IDX_K, CMN_DSBUFF(IDX_K)
         END IF
  106 CONTINUE
C     ---- CASE 3 ----
      DO 107 IDX_K = 1, 2048
         CMN_DSBUFF(IDX_K) = 0
  107 CONTINUE
      CMN_DSBUFF(1) = 4
      CMN_DSBUFF(2) = 1
      CMN_DSBUFF(3) = 2
      CMN_DSBUFF(4) = 3
      CMN_DSBUFF(5) = 4
      CMN_DSBUFF(6) = 1
      CMN_DSBUFF(7) = 2
      CMN_DSBUFF(8) = 3
      CMN_DSBUFF(9) = 4
      CMN_DSBUFF(10) = 1
      CMN_DSBUFF(11) = 2
      CMN_DSBUFF(12) = 3
      CMN_DSBUFF(13) = 4
      CMN_DSBUFF(14) = 1
      CMN_DSBUFF(15) = 2
      CMN_DSBUFF(16) = 3
      A_II = 4
      DO 108 IDX_K = 1, 10000
         A_IARR(IDX_K) = 0
  108 CONTINUE
      A_IARR(1) = 3
      A_IARR(2) = 4
      A_IARR(3) = 1
      A_IARR(4) = 2
      A_IARR(5) = 3
      A_IARR(6) = 4
      A_IARR(7) = 1
      A_IARR(8) = 2
      A_IARR(9) = 3
      A_IARR(10) = 4
      A_IARR(11) = 1
      A_IARR(12) = 2
      A_IARR(13) = 3
      A_IARR(14) = 4
      A_IARR(15) = 1
      A_IARR(16) = 2
      A_IARR(17) = 3
      A_IARR(18) = 4
      A_IARR(19) = 1
      A_IARR(20) = 2
      A_IARR(21) = 3
      A_IARR(22) = 4
      A_IARR(23) = 1
      A_IARR(24) = 2
      A_IARR(25) = 3
      A_IARR(26) = 4
      A_IARR(27) = 1
      A_IARR(28) = 2
      A_IARR(29) = 3
      A_IARR(30) = 4
      A_IARR(31) = 1
      A_IARR(32) = 2
      A_LEN = 6
      CALL DSHXDD(A_II, A_IARR, A_LEN)
      WRITE (6, 900) 3
      DO 109 IDX_K = 1, 2048
         IF (CMN_DSBUFF(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'DSBUFF', IDX_K, CMN_DSBUFF(IDX_K)
         END IF
  109 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
