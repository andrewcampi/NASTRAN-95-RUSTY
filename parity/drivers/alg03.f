      PROGRAM ALG0DR
C     Auto-generated bit-exact parity driver for ALG03 (Rusty Etch).
      INTEGER CMN_UD3PRT(2048)
      COMMON /UD3PRT/ CMN_UD3PRT
      INTEGER CMN_UPAGE(2048)
      COMMON /UPAGE/ CMN_UPAGE
      INTEGER A_LNCT
      INTEGER A_L
      INTEGER IDX_K
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         CMN_UD3PRT(IDX_K) = 0
  101 CONTINUE
      CMN_UD3PRT(1) = 1
      CMN_UD3PRT(2) = 2
      CMN_UD3PRT(3) = 3
      CMN_UD3PRT(4) = 4
      CMN_UD3PRT(5) = 5
      CMN_UD3PRT(6) = 6
      CMN_UD3PRT(7) = 0
      CMN_UD3PRT(8) = 1
      CMN_UD3PRT(9) = 2
      CMN_UD3PRT(10) = 3
      CMN_UD3PRT(11) = 4
      CMN_UD3PRT(12) = 5
      CMN_UD3PRT(13) = 6
      CMN_UD3PRT(14) = 0
      CMN_UD3PRT(15) = 1
      CMN_UD3PRT(16) = 2
      DO 102 IDX_K = 1, 2048
         CMN_UPAGE(IDX_K) = 0
  102 CONTINUE
      CMN_UPAGE(1) = 1
      CMN_UPAGE(2) = 2
      CMN_UPAGE(3) = 3
      CMN_UPAGE(4) = 4
      CMN_UPAGE(5) = 5
      CMN_UPAGE(6) = 6
      CMN_UPAGE(7) = 0
      CMN_UPAGE(8) = 1
      CMN_UPAGE(9) = 2
      CMN_UPAGE(10) = 3
      CMN_UPAGE(11) = 4
      CMN_UPAGE(12) = 5
      CMN_UPAGE(13) = 6
      CMN_UPAGE(14) = 0
      CMN_UPAGE(15) = 1
      CMN_UPAGE(16) = 2
      A_LNCT = 1
      A_L = 4
      CALL ALG03(A_LNCT, A_L)
      WRITE (6, 900) 1
      WRITE (6, 908) 'LNCT', 1, A_LNCT
      DO 103 IDX_K = 1, 2048
         IF (CMN_UD3PRT(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'UD3PRT', IDX_K, CMN_UD3PRT(IDX_K)
         END IF
  103 CONTINUE
      DO 104 IDX_K = 1, 2048
         IF (CMN_UPAGE(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'UPAGE', IDX_K, CMN_UPAGE(IDX_K)
         END IF
  104 CONTINUE
C     ---- CASE 2 ----
      DO 105 IDX_K = 1, 2048
         CMN_UD3PRT(IDX_K) = 0
  105 CONTINUE
      CMN_UD3PRT(1) = 4
      CMN_UD3PRT(2) = 5
      CMN_UD3PRT(3) = 6
      CMN_UD3PRT(4) = 0
      CMN_UD3PRT(5) = 1
      CMN_UD3PRT(6) = 2
      CMN_UD3PRT(7) = 3
      CMN_UD3PRT(8) = 4
      CMN_UD3PRT(9) = 5
      CMN_UD3PRT(10) = 6
      CMN_UD3PRT(11) = 0
      CMN_UD3PRT(12) = 1
      CMN_UD3PRT(13) = 2
      CMN_UD3PRT(14) = 3
      CMN_UD3PRT(15) = 4
      CMN_UD3PRT(16) = 5
      DO 106 IDX_K = 1, 2048
         CMN_UPAGE(IDX_K) = 0
  106 CONTINUE
      CMN_UPAGE(1) = 4
      CMN_UPAGE(2) = 5
      CMN_UPAGE(3) = 6
      CMN_UPAGE(4) = 0
      CMN_UPAGE(5) = 1
      CMN_UPAGE(6) = 2
      CMN_UPAGE(7) = 3
      CMN_UPAGE(8) = 4
      CMN_UPAGE(9) = 5
      CMN_UPAGE(10) = 6
      CMN_UPAGE(11) = 0
      CMN_UPAGE(12) = 1
      CMN_UPAGE(13) = 2
      CMN_UPAGE(14) = 3
      CMN_UPAGE(15) = 4
      CMN_UPAGE(16) = 5
      A_LNCT = 0
      A_L = 0
      CALL ALG03(A_LNCT, A_L)
      WRITE (6, 900) 2
      WRITE (6, 908) 'LNCT', 1, A_LNCT
      DO 107 IDX_K = 1, 2048
         IF (CMN_UD3PRT(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'UD3PRT', IDX_K, CMN_UD3PRT(IDX_K)
         END IF
  107 CONTINUE
      DO 108 IDX_K = 1, 2048
         IF (CMN_UPAGE(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'UPAGE', IDX_K, CMN_UPAGE(IDX_K)
         END IF
  108 CONTINUE
C     ---- CASE 3 ----
      DO 109 IDX_K = 1, 2048
         CMN_UD3PRT(IDX_K) = 0
  109 CONTINUE
      CMN_UD3PRT(1) = 0
      CMN_UD3PRT(2) = 1
      CMN_UD3PRT(3) = 2
      CMN_UD3PRT(4) = 3
      CMN_UD3PRT(5) = 4
      CMN_UD3PRT(6) = 5
      CMN_UD3PRT(7) = 6
      CMN_UD3PRT(8) = 0
      CMN_UD3PRT(9) = 1
      CMN_UD3PRT(10) = 2
      CMN_UD3PRT(11) = 3
      CMN_UD3PRT(12) = 4
      CMN_UD3PRT(13) = 5
      CMN_UD3PRT(14) = 6
      CMN_UD3PRT(15) = 0
      CMN_UD3PRT(16) = 1
      DO 110 IDX_K = 1, 2048
         CMN_UPAGE(IDX_K) = 0
  110 CONTINUE
      CMN_UPAGE(1) = 0
      CMN_UPAGE(2) = 1
      CMN_UPAGE(3) = 2
      CMN_UPAGE(4) = 3
      CMN_UPAGE(5) = 4
      CMN_UPAGE(6) = 5
      CMN_UPAGE(7) = 6
      CMN_UPAGE(8) = 0
      CMN_UPAGE(9) = 1
      CMN_UPAGE(10) = 2
      CMN_UPAGE(11) = 3
      CMN_UPAGE(12) = 4
      CMN_UPAGE(13) = 5
      CMN_UPAGE(14) = 6
      CMN_UPAGE(15) = 0
      CMN_UPAGE(16) = 1
      A_LNCT = -2
      A_L = -2
      CALL ALG03(A_LNCT, A_L)
      WRITE (6, 900) 3
      WRITE (6, 908) 'LNCT', 1, A_LNCT
      DO 111 IDX_K = 1, 2048
         IF (CMN_UD3PRT(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'UD3PRT', IDX_K, CMN_UD3PRT(IDX_K)
         END IF
  111 CONTINUE
      DO 112 IDX_K = 1, 2048
         IF (CMN_UPAGE(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'UPAGE', IDX_K, CMN_UPAGE(IDX_K)
         END IF
  112 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
      END
